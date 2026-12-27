"""Experiment with project-local Markdown instructions against a frozen suite."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import stat
import subprocess
import sys
import tempfile

ROOT = Path.cwd().resolve()
STATE = Path(".adlc")
REPORT = STATE / "optimization.json"


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def local(value, markdown=False):
    path = Path(value)
    if not path.is_absolute():
        path = ROOT / path
    require(path.resolve() == path and ROOT in path.parents, "expected a local, non-linked path")
    if markdown:
        require(path.suffix.lower() == ".md" and ".git" not in path.parts, "expected Markdown")
        for name in (".agents", ".codex", ".config/skillshare", ".claude"):
            require(Path.home() / name not in path.parents, "global skills cannot be edited")
    return path


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def atomic(path, data, mode=0o600):
    path = local(path)
    path.parent.mkdir(exist_ok=True, parents=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as output:
        output.write(data)
        os.fchmod(output.fileno(), mode)
        output.flush()
        os.fsync(output.fileno())
    os.replace(output.name, path)


def dump(path, data):
    atomic(path, json.dumps(data, indent=2).encode() + b"\n")


def golden(raw):
    suite = json.loads(raw)
    require(isinstance(suite, list) and suite, "expected a nonempty case array")
    ids = set()
    for case in suite:
        require(isinstance(case, dict) and all(isinstance(v, str) for v in case.values())
                and {"id", "input"} <= case.keys() <= {"id", "input", "expected", "contains", "hint"}
                and len({"expected", "contains"} & case.keys()) == 1
                and case.get("contains", "x").strip(), "invalid golden case")
        key = case["id"]
        require(re.fullmatch(r"[\w.-]{1,64}", key) and key not in ids, "invalid or duplicate ID")
        ids.add(key)
    return suite


def score(path, models, suite, args):
    scores = {}
    for label, argv in models.items():
        outcomes = {}
        for case in suite:
            count = 0
            for _ in range(args.repeat):
                trial = subprocess.run(argv, input=case["input"].encode(), stdout=subprocess.PIPE,
                                       stderr=subprocess.DEVNULL, timeout=args.timeout,
                                       env=dict(os.environ, ADLC_SKILL_PATH=str(path)))
                require(trial.returncode == 0, f"{label} failed to run case {case['id']}")
                text = trial.stdout.decode()
                count += (text == case["expected"] if "expected" in case else case["contains"] in text)
            outcomes[case["id"]] = count
        scores[label] = outcomes
    return scores


def delta(before, after):
    require(before and before.keys() == after.keys(), "mismatched model labels")
    differences = []
    for label, cases in before.items():
        require(cases and cases.keys() == after[label].keys(), "mismatched cases")
        for key, count in cases.items():
            differences.append(after[label][key] - count)
    return sum(differences), min(differences) < 0


def file_info(path):
    return {"path": str(path.relative_to(ROOT)), "sha256": digest(path.read_bytes())}


def compare(args):
    require(1 <= args.repeat <= 100 and 1 <= args.timeout <= 3600, "invalid repeat or timeout")
    require(args.auto or args.candidate, "provide --auto or --candidate")
    models = {}
    for runner in args.model:
        label, _, command = runner.partition("=")
        argv = shlex.split(command)
        require(re.fullmatch(r"[\w.-]{1,64}", label) and label not in models and argv,
                "supply unique --model NAME=COMMAND entries")
        models[label] = argv

    path = local(args.baseline, True)
    case_path = local(args.cases)
    raw = case_path.read_bytes()
    suite = golden(raw)
    holdout = None
    if args.holdout:
        holdout_path = local(args.holdout)
        holdout = file_info(holdout_path)
        extra = golden(holdout_path.read_bytes())
        require({case["id"] for case in suite}.isdisjoint(case["id"] for case in extra),
                "holdout IDs must be distinct")
        suite += [{k: v for k, v in case.items() if k != "hint"} for case in extra]
    baseline = file_info(path)
    original = path.read_bytes()
    before = score(path, models, suite, args)
    candidates = [local(name, True) for name in args.candidate]
    failed = [case for case in suite if any(row[case["id"]] < args.repeat for row in before.values())]
    if args.auto:
        hints = list(dict.fromkeys(case["hint"].strip() for case in failed if case.get("hint", "").strip()))
        if hints:
            content = original.rstrip() + b"\n\n## Behavioral guidance\n\n"
            content += "".join(f"- {hint}\n" for hint in hints).encode()
            generated = local(STATE / "candidates" / (digest(content) + ".md"), True)
            atomic(generated, content)
            candidates.append(generated)
    results = []
    for candidate in candidates:
        entry = file_info(candidate)
        require(entry["sha256"] != baseline["sha256"], "candidate equals baseline")
        scores = score(candidate, models, suite, args)
        require(entry == file_info(candidate), "candidate changed during trial")
        gain, regressed = delta(before, scores)
        entry.update(scores=scores, gain=gain, regressed=regressed)
        results.append(entry)
    require(file_info(path) == baseline and raw == case_path.read_bytes(), "inputs changed during trial")
    if holdout:
        checked(holdout, False)
    eligible = [item for item in results if item["gain"] > 0 and not item["regressed"]]
    best = max(eligible, key=lambda item: item["gain"], default=None)
    report = dict(ok=bool(best), repeat=args.repeat, suite=file_info(case_path),
                  baseline=baseline, holdout=holdout, before=before, candidates=results,
                  selected=best["path"] if best else None,
                  failed_cases=[c["id"] for c in failed])
    dump(REPORT, report)
    return report


def checked(entry, markdown=True):
    path = local(entry["path"], markdown)
    require(file_info(path) == {k: entry[k] for k in ("path", "sha256")}, "changed experiment input")
    return path


def change(args):
    target = local(args.target, True)
    current = file_info(target)
    original = target.read_bytes()
    versions = local(STATE / "versions" / digest(current["path"].encode()))
    if args.action == "apply":
        report = json.loads(local(args.report).read_bytes())
        require(report["ok"] and current == report["baseline"], "no improvement or target has changed")
        checked(report["suite"], False)
        if report["holdout"]:
            checked(report["holdout"], False)
        winner = next((item for item in report["candidates"] if item["path"] == report["selected"]), None)
        require(winner, "no winning candidate")
        gain, regression = delta(report["before"], winner["scores"])
        require(gain > 0 and not regression, "no safe improvement")
        replacement = checked(winner).read_bytes()
        require(digest(replacement) == winner["sha256"], "candidate changed")
        atomic(versions / current["sha256"], original)
        dump(versions / (digest(replacement) + ".json"), current)
    else:
        record = json.loads(local(versions / (current["sha256"] + ".json")).read_bytes())
        require(record["path"] == current["path"] and re.fullmatch("[0-9a-f]{64}", record["sha256"]),
                "invalid rollback manifest")
        replacement = local(versions / record["sha256"]).read_bytes()
        require(digest(replacement) == record["sha256"], "damaged backup")
    require(target.read_bytes() == original, "target changed during update")
    atomic(target, replacement, stat.S_IMODE(target.stat().st_mode))
    return dict(ok=True, action=args.action, target=file_info(target), previous=current["sha256"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    trial = sub.add_parser("compare")
    trial.add_argument("--cases", required=True)
    trial.add_argument("--baseline", required=True)
    trial.add_argument("--holdout")
    trial.add_argument("--candidate", action="append", default=[])
    trial.add_argument("--auto", action="store_true")
    trial.add_argument("--model", required=True, action="append")
    trial.add_argument("--repeat", type=int, default=3)
    trial.add_argument("--timeout", type=int, default=60)
    apply = sub.add_parser("apply")
    apply.add_argument("--report", default=str(REPORT))
    rollback = sub.add_parser("rollback")
    for action in (apply, rollback):
        action.add_argument("--target", required=True)
    for action in (trial, apply, rollback):
        action.add_argument("--json", action="store_true")
    args = parser.parse_args()
    try:
        result = compare(args) if args.action == "compare" else change(args)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.TimeoutExpired) as error:
        print(f"optimize: {error}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result))
    elif args.action == "compare":
        print(result["selected"] or "No safe improvement", "— review .adlc/optimization.json")
    else:
        print(args.action, result["target"]["path"], result["target"]["sha256"])
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
