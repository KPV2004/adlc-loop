"""Compare two trusted local commands on the same behavioral cases."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import statistics
import subprocess
import sys
import tempfile
import time


def command(value):
    try:
        argv = shlex.split(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error)) from error
    if not argv or not argv[0]:
        raise argparse.ArgumentTypeError("provide a trusted executable and optional arguments")
    return argv


def cases_from(raw, judge):
    cases = json.loads(raw)
    if not isinstance(cases, list) or not cases:
        raise ValueError("expected a nonempty JSON array of cases")
    seen = set()
    for n, case in enumerate(cases, 1):
        if not isinstance(case, dict) or case.keys() - {
            "id", "input", "expected", "contains", "exit", "rubric"
        }:
            raise ValueError(f"case {n} has invalid fields")
        if any(not isinstance(v, str) for k, v in case.items() if k != "exit"):
            raise ValueError(f"case {n} requires string fields")
        key = case.get("id", "")
        if not re.fullmatch(r"[A-Za-z0-9_.-]{1,64}", key) or key in seen:
            raise ValueError(f"case {n} needs a unique, short ID")
        seen.add(key)
        status = case.get("exit", 0)
        if type(status) is not int or not 0 <= status <= 255:
            raise ValueError(f"invalid exit code for {key}")
        if not {"expected", "contains", "rubric", "exit"}.intersection(case):
            raise ValueError(f"{key} needs an assertion")
        for field in ("contains", "rubric"):
            if field in case and not case[field].strip():
                raise ValueError(f"{key} needs nonempty {field}")
        if "rubric" in case and not judge:
            raise ValueError(f"{key} requires an explicit --judge command")
    return cases


def invoke(argv, data, timeout):
    try:
        return subprocess.run(argv, input=data.encode(), stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL, timeout=timeout, check=False)
    except subprocess.TimeoutExpired as error:
        raise ValueError(f"command exceeded {timeout}s timeout") from error


def observe(case, argv, args):
    start = time.perf_counter_ns()
    result = invoke(argv, case.get("input", ""), args.timeout)
    elapsed = (time.perf_counter_ns() - start) / 1_000_000
    output = result.stdout.decode()
    failures = []
    if result.returncode != case.get("exit", 0):
        failures.append("exit")
    if "expected" in case and output != case["expected"]:
        failures.append("expected")
    if "contains" in case and case["contains"] not in output:
        failures.append("contains")
    if "rubric" in case:
        request = {"rubric": case["rubric"], "input": case.get("input", ""), "output": output}
        reply = invoke(args.judge, json.dumps(request) + "\n", args.timeout)
        if reply.returncode:
            raise ValueError(f"judge failed for {case['id']}")
        verdict = json.loads(reply.stdout)
        if not isinstance(verdict, dict) or type(verdict.get("pass")) is not bool:
            raise ValueError("expected a JSON object with a boolean pass field from judge")
        if not verdict["pass"]:
            failures.append("rubric")
    return {"passed": not failures, "failed_checks": failures, "ms": round(elapsed, 3)}


def summary(samples):
    passed = sum(item["passed"] for item in samples)
    return {"runs": len(samples), "passed": passed, "failed": len(samples) - passed,
            "median_ms": statistics.median(item["ms"] for item in samples)}


def recommend(before, after, regressions, repeats):
    if regressions:
        return "Reproduce the regressed cases before adopting this change."
    if after["failed"]:
        return "Resolve remaining behavioral failures and repeat the comparison."
    if before["failed"]:
        return "Review the improved cases and retain them as regression tests."
    if repeats < 3:
        return "Collect more paired samples before drawing timing conclusions."
    if after["median_ms"] > before["median_ms"] * 1.1:
        return "Investigate the slower candidate on an isolated fixture."
    return "Preserve current checks and validate on another project before changing shared rules."


def compare(args):
    raw = args.cases.read_bytes()
    cases = cases_from(raw, args.judge)
    samples = {"before": [], "after": []}
    details = []
    regressions = []
    for case in cases:
        trial = {"id": case["id"], "before": [], "after": []}
        for n in range(args.repeat):
            order = ("before", "after") if n % 2 == 0 else ("after", "before")
            for side in order:
                sample = observe(case, getattr(args, side), args)
                samples[side].append(sample)
                trial[side].append(sample)
        if summary(trial["after"])["passed"] < summary(trial["before"])["passed"]:
            regressions.append(case["id"])
        details.append(trial)
    before, after = summary(samples["before"]), summary(samples["after"])
    return {
        "ok": after["failed"] == 0, "before": before, "after": after,
        "repeat": args.repeat, "suite_sha256": hashlib.sha256(raw).hexdigest(),
        "judged": any("rubric" in case for case in cases), "regressions": regressions,
        "recommendation": recommend(before, after, regressions, args.repeat),
        "cases": details,
    }


def save(report):
    path = Path(".adlc/comparison.json")
    path.parent.mkdir(exist_ok=True)
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as output:
        json.dump(report, output, indent=2)
        output.write("\n")
    os.replace(output.name, path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases", required=True, type=Path)
    for flag in ("--before", "--after", "--judge"):
        parser.add_argument(flag, type=command, required=flag != "--judge")
    parser.add_argument("--repeat", type=int, default=3)
    parser.add_argument("--timeout", type=int, default=30)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if not 1 <= args.repeat <= 100 or not 1 <= args.timeout <= 3600:
        parser.error("expected --repeat 1..100 and --timeout 1..3600")
    try:
        report = compare(args)
        save(report)
    except (OSError, ValueError) as error:
        print(f"benchmark: {error}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(report))
    else:
        for side in ("before", "after"):
            data = report[side]
            print(f"{side} {data['passed']}/{data['runs']} passed, median {data['median_ms']:.3f} ms")
        print(report["recommendation"])
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
