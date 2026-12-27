"""Local usage and release feedback. No prompts, raw logs, or user identifiers."""
import argparse
from collections import Counter
from decimal import Decimal, InvalidOperation
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import time

ROOT = Path(".adlc")
LEDGER = ROOT / "events.jsonl"
LABEL = re.compile(r"[a-zA-Z0-9_.:/-]{1,100}")
KINDS = ("usage", "incident", "feedback", "resolved")
SEVERITIES = ("low", "medium", "high")


def normalize(row):
    if not isinstance(row, dict) or row.get("kind") not in KINDS:
        raise ValueError("expected a usage, incident, feedback or resolved event")
    data = {"kind": row["kind"]}
    names = ["release", "id"]
    if row["kind"] == "usage":
        names += ["agent", "stage", "model"]
        for name in ("input_tokens", "output_tokens", "latency_ms"):
            n = row.get(name)
            if type(n) is not int or not 0 <= n <= 10**12:
                raise ValueError(f"invalid {name}")
            data[name] = n
    elif row["kind"] == "resolved":
        names += ["check"]
    else:
        names += ["topic", "severity"]
        if row.get("severity") not in SEVERITIES:
            raise ValueError("severity must be low, medium or high")
    for name in names:
        if not isinstance(row.get(name), str) or not LABEL.fullmatch(row[name]):
            raise ValueError(f"invalid {name} label")
        data[name] = row[name]
    return data


def rate_cost(item, prices):
    if item["model"] not in prices:
        return None
    rate = prices[item["model"]]
    total = Decimal(0)
    for side in ("input", "output"):
        value = Decimal(str(rate[side]))
        if not value.is_finite() or not 0 <= value <= 10**9:
            raise ValueError("invalid price")
        total += item[side + "_tokens"] * value
    return total / 1000000


def report(rows, prices):
    counts = Counter()
    alerts, groups = {}, {}
    total = Decimal(0)
    for event in rows:
        kind = event["kind"]
        counts[kind] += 1
        if kind == "resolved":
            alerts.pop(event["id"], None)
        elif kind != "usage":
            alerts[event["id"]] = event
        else:
            key = tuple(event[k] for k in ("release", "agent", "stage", "model"))
            group = groups.setdefault(key, {k:event[k] for k in ("release","agent","stage","model")})
            for field in ("input_tokens", "output_tokens", "latency_ms"):
                group[field] = group.get(field, 0) + event[field]
            group["calls"] = group.get("calls", 0) + 1
            cost = rate_cost(event, prices)
            if cost is None:
                counts["unpriced"] += 1
            else:
                total += cost
    cases = sorted(alerts.values(), key=lambda e: SEVERITIES.index(e["severity"]), reverse=True)
    for case in cases:
        case["action"] = "Reproduce " + case["topic"] + " and add a regression check for " + case["id"]
    return dict(calls=counts["usage"], unpriced=counts["unpriced"], priced_usd=str(total),
                usage=list(groups.values()), open=cases, resolved=counts["resolved"])


def events(path):
    with path.open(encoding="utf8") as stream:
        for line in stream:
            if line.strip():
                yield normalize(json.loads(line))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--import", dest="source", type=Path, help="sanitized JSON Lines export")
    p.add_argument("--prices", type=Path, help="JSON map of model to USD per million input/output")
    p.add_argument("--json", action="store_true")
    args = p.parse_args()
    if ROOT.is_symlink() or LEDGER.is_symlink():
        p.error("unexpected ledger symlink")
    ROOT.mkdir(exist_ok=True)
    prices = json.loads(args.prices.read_text()) if args.prices else {}
    if not isinstance(prices, dict):
        p.error("expected a pricing object")
    rows = list(events(LEDGER)) if LEDGER.exists() else []
    existing = {}
    active = set()
    prior = len({(event["kind"],event["id"]) for event in rows})
    for event in rows + (list(events(args.source)) if args.source else []):
        key = (event["kind"], event["id"])
        if key in existing:
            if existing[key] != event:
                p.error("conflicting event ID")
            continue
        if event["kind"] == "resolved":
            if event["id"] not in active:
                p.error("resolution needs a matching open event")
            active.remove(event["id"])
        elif event["kind"] != "usage":
            if event["id"] in active or ("resolved",event["id"]) in existing:
                p.error("use unique incident and feedback IDs")
            active.add(event["id"])
        existing[key] = event
    additions = list(existing.values())[prior:]
    summary = report([dict(item) for item in existing.values()], prices)
    if additions:
        with LEDGER.open("a", encoding="utf8") as out:
            for item in additions:
                print(json.dumps(dict(item, at=int(time.time()))), file=out)
    with tempfile.NamedTemporaryFile(mode="w", dir=ROOT, delete=False) as out:
        json.dump(summary, out)
    os.replace(out.name, ROOT / "observations.json")
    print(json.dumps(summary, indent=None if args.json else 2))


if __name__ == "__main__":
    try:
        main()
    except (InvalidOperation, OSError, ValueError, TypeError, KeyError) as error:
        print(f"observe: {error}", file=sys.stderr)
        sys.exit(2)
