"""Convert sanitized application health samples into project-local incidents."""
import argparse
from contextlib import closing
import hashlib
import json
import math
import os
from pathlib import Path
import re
import sqlite3
import sys
import tempfile
import time

ROOT = Path(".adlc")
DATABASE = ROOT / "monitor.sqlite3"
EVENTS = ROOT / "monitor.jsonl"
PLAN = ROOT / "regression-plan.json"
LABEL = re.compile(r"[A-Za-z0-9_.-]{1,80}")
SCHEMA = """
CREATE TABLE IF NOT EXISTS seen (sample TEXT PRIMARY KEY, fingerprint TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS groups_state (
    release TEXT, topic TEXT, incident TEXT, failures INTEGER,
    successes INTEGER, probe TEXT, PRIMARY KEY(release, topic)
);
CREATE TABLE IF NOT EXISTS transitions (seq INTEGER PRIMARY KEY, event TEXT NOT NULL);
"""


def digest(*items):
    return hashlib.sha256(json.dumps(items).encode()).hexdigest()


def sample(line):
    row = json.loads(line)
    if not isinstance(row, dict):
        raise ValueError
    for field in ("id", "release", "topic"):
        if not isinstance(row.get(field), str) or not LABEL.fullmatch(row[field]):
            raise ValueError
    if row.get("status") not in ("ok", "error"):
        raise ValueError
    probe = row.get("check") if row["status"] == "ok" else ""
    if row["status"] == "ok" and (not isinstance(probe, str) or not LABEL.fullmatch(probe)):
        raise ValueError
    return digest(row["id"]), row["release"], row["topic"], probe


def process(db, item, args):
    key, release, topic, probe = item
    fingerprint = digest(release, topic, probe)
    existing = db.execute("SELECT fingerprint FROM seen WHERE sample=?", (key,)).fetchone()
    if existing:
        if existing[0] != fingerprint:
            raise ValueError("conflicting sample ID")
        return 0, 0
    db.execute("INSERT INTO seen VALUES (?,?)", (key, fingerprint))
    state = db.execute(
        "SELECT incident, failures, successes, probe FROM groups_state WHERE release=? AND topic=?",
        (release, topic),
    ).fetchone()
    incident, failures, successes, previous = state or (None, 0, 0, "")
    event = None
    if not probe:
        successes = 0
        failures += 1
        if not incident and failures >= args.threshold:
            incident = "mon-" + digest(release, topic, key)
            event = dict(kind="incident", id=incident, release=release, topic=topic,
                         severity=args.severity)
    else:
        failures = 0
        if incident:
            successes = successes + 1 if previous == probe else 1
            if successes >= args.recover:
                event = dict(kind="resolved", id=incident, release=release, check=probe)
                incident, successes = None, 0
    db.execute("INSERT OR REPLACE INTO groups_state VALUES (?,?,?,?,?,?)",
               (release, topic, incident, failures, successes, probe))
    if event:
        db.execute("INSERT INTO transitions(event) VALUES (?)", (json.dumps(event),))
    return 1, int(event is not None)


def scan(db, args, last):
    accepted = emitted = 0
    with db, args.source.open("rb") as stream:
        db.execute("BEGIN IMMEDIATE")
        # Only consume bytes present at poll start, even if the writer is faster.
        end = os.fstat(stream.fileno()).st_size
        number = 0
        while stream.tell() < end:
            number += 1
            line = stream.readline(min(65537, end - stream.tell()))
            if not line:
                raise ValueError("health file truncated during poll, retry with a stable export")
            if len(line) > 65536:
                raise ValueError(f"oversized sample on line {number}")
            if not last and not line.endswith(b"\n"):
                break
            if not line.strip():
                continue
            try:
                item = sample(line)
            except (ValueError, RecursionError):
                raise ValueError(f"invalid health sample on line {number}") from None
            added, changed = process(db, item, args)
            accepted += added
            emitted += changed
    return accepted, emitted


def publish(path, content):
    with tempfile.NamedTemporaryFile(mode="w", dir=ROOT, delete=False) as out:
        out.write(content)
    os.replace(out.name, path)


def export(db):
    # Rebuild exports from committed transitions, including after an interrupted export.
    with db:
        db.execute("BEGIN IMMEDIATE")
        cases, lines = {}, []
        for (raw,) in db.execute("SELECT event FROM transitions ORDER BY seq"):
            lines.append(raw + "\n")
            event = json.loads(raw)
            key = event["id"]
            if event["kind"] == "incident":
                cases[key] = dict(id=key, release=event["release"], topic=event["topic"],
                                  severity=event["severity"], status="open",
                                  recommendation="Reproduce the failing health check in an isolated "
                                  "fixture. Add a regression test for failure and recovery.")
            else:
                cases[key].update(status="recovered", check=event["check"],
                                  recommendation="Retain a regression test and verify the root cause.")
        publish(EVENTS, "".join(lines))
        publish(PLAN, json.dumps({"cases": list(cases.values())}, indent=2) + "\n")
        return sum(case["status"] == "open" for case in cases.values())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--threshold", type=int, default=3)
    parser.add_argument("--recover", type=int, default=2)
    parser.add_argument("--severity", choices=("low", "medium", "high"), default="high")
    parser.add_argument("--watch", type=int, default=1, help="number of polls including the first")
    parser.add_argument("--interval", type=float, default=5, help="seconds between polls")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if min(args.threshold, args.recover) < 1 or not 1 <= args.watch <= 10000:
        parser.error("threshold and recovery must be positive, watch must be 1..10000")
    if not math.isfinite(args.interval) or not 0.01 <= args.interval <= 3600:
        parser.error("interval must be 0.01..3600 seconds")
    if any(path.is_symlink() for path in (ROOT, DATABASE, EVENTS, PLAN)):
        parser.error("unexpected monitor output symlink")
    if ROOT.resolve() in args.source.resolve().parents:
        parser.error("source must be outside .adlc")
    ROOT.mkdir(mode=0o700, exist_ok=True)
    accepted = emitted = 0
    with closing(sqlite3.connect(DATABASE)) as db:
        db.executescript(SCHEMA)
        for poll in range(args.watch):
            if poll:
                time.sleep(args.interval)
            if args.source.is_symlink() or not args.source.is_file():
                parser.error("source must be a regular local file")
            added, changed = scan(db, args, poll == args.watch - 1)
            accepted += added
            emitted += changed
            if changed or not poll:
                active = export(db)
    print(json.dumps(dict(polls=args.watch, accepted=accepted, emitted=emitted, open=active,
                          events=str(EVENTS), plan=str(PLAN)), indent=None if args.json else 2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, sqlite3.Error) as error:
        print(f"monitor: {error}", file=sys.stderr)
        sys.exit(2)
