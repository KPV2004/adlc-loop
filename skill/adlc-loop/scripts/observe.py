"""Local usage and release feedback. No prompts, raw logs, or user identifiers."""
import argparse
from collections import Counter
from decimal import Decimal, InvalidOperation
import hashlib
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
        for name in ("input_tokens", "output_tokens", "latency_ms", "cached_input_tokens", "cache_write_input_tokens"):
            if name == "latency_ms" and row.get(name) is None:
                continue
            n = row.get(name, 0 if name.startswith("cache") else None)
            if type(n) is not int or not 0 <= n <= 10**12:
                raise ValueError(f"invalid {name}")
            data[name] = n
        if data["cached_input_tokens"] + data["cache_write_input_tokens"] > data["input_tokens"]:
            raise ValueError("cached tokens exceed input tokens")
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
    for side in ("input", "output", "cached_input", "cache_write_input"):
        n = item[side + "_tokens"]
        if side == "input":
            n -= item["cached_input_tokens"] + item["cache_write_input_tokens"]
        if not n:
            continue
        if side not in rate:
            return None
        value = Decimal(str(rate[side]))
        if not value.is_finite() or not 0 <= value <= 10**9:
            raise ValueError("invalid price")
        total += n * value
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
            if "latency_ms" not in event:
                group["missing_latency"] = group.get("missing_latency",0) + 1
            for field in ("input_tokens", "output_tokens", "cached_input_tokens", "cache_write_input_tokens", "latency_ms"):
                if field not in event:
                    continue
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


def codex_events(thread, home):
    """Use cumulative deltas. Repeated snapshots and replayed logs must not double count."""
    if not re.fullmatch(r"[0-9a-fA-F-]{32,40}", thread):
        raise ValueError("no active Codex thread ID")
    paths = list((home / "sessions").glob("*/*/*/rollout-*-" + thread + ".jsonl"))
    if len(paths) != 1 or paths[0].is_symlink() or not paths[0].is_file():
        raise ValueError("expected one regular rollout for this Codex thread")
    previous = [0] * 4
    model = "unknown"
    found = False
    with paths[0].open("rb") as stream:
        for line in stream:
            if not line.endswith(b"\n"):
                break  # writer is still appending
            if b'token_count' not in line and b'turn_context' not in line:
                continue
            event = json.loads(line)
            payload = event.get("payload")
            if not isinstance(payload, dict):
                continue
            if event.get("type") == "turn_context":
                model = payload.get("model") or "unknown"
                continue
            if event.get("type") != "event_msg" or payload.get("type") != "token_count":
                continue
            usage = (payload.get("info") or {}).get("total_token_usage")
            if not usage:
                continue
            counters = [usage["input_tokens"], usage["output_tokens"],
                        usage.get("cached_input_tokens", 0), usage.get("cache_write_input_tokens", 0)]
            if any(type(n) is not int or n < 0 for n in counters):
                raise ValueError("bad token counters")
            if counters == previous:
                continue
            delta = [n - old for n, old in zip(counters, previous)]
            if min(delta) < 0:
                raise ValueError("counter reset inside session, review export before importing")
            found = True
            previous = counters
            key = hashlib.sha256((thread + str(counters)).encode()).hexdigest()
            yield normalize(dict(kind="usage", release="session", stage="session",
                                 agent="codex", model=model, id=key, input_tokens=delta[0],
                                 output_tokens=delta[1], cached_input_tokens=delta[2],
                                 cache_write_input_tokens=delta[3]))
    if not found:
        raise ValueError("no usable token counts for current session")


def agent_events(stream):
    """Normalize per-call usage only, ignoring messages without usage."""
    for line in stream:
        if not line.strip():
            continue
        event = json.loads(line)
        usage = event.get("usage")
        if not isinstance(usage, dict):
            continue
        # The adapter contract counts cache reads/writes inside total input.
        row = {name: event[name] for name in ("id","agent","model","release","stage")}
        row.update(kind="usage", latency_ms=event.get("latency_ms"))
        for name in ("input_tokens","output_tokens","cached_input_tokens","cache_write_input_tokens"):
            if name in usage:
                row[name] = usage[name]
        yield normalize(row)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    source = p.add_mutually_exclusive_group()
    source.add_argument("--codex-current", action="store_true", help="count this Codex session only")
    source.add_argument("--agent-stdin", action="store_true", help="per-call usage JSON Lines from stdin")
    source.add_argument("--import", dest="source", type=Path, help="sanitized JSON Lines export")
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
    if args.codex_current:
        incoming = list(codex_events(os.environ.get("CODEX_THREAD_ID", ""), Path(os.environ.get("CODEX_HOME", Path.home()/".codex"))))
    elif args.agent_stdin:
        incoming = list(agent_events(sys.stdin))
    else:
        incoming = list(events(args.source)) if args.source else []
    for event in rows + incoming:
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
    except (InvalidOperation, OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        print(f"observe: {error}", file=sys.stderr)
        sys.exit(2)
