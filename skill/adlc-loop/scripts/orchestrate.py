"""Inspect a task DAG or run one wave of trusted workers in disposable Git worktrees."""
import argparse
import concurrent.futures
import graphlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def role(task):
    if task.get("role", "auto") != "auto":
        return task["role"]
    paths = " ".join(task["files"]).lower()
    if re.search(r"\b(test|tests|spec)\b|test_", paths):
        return "test-engineer"
    if re.search(r"\.(css|tsx|jsx|vue|svelte|html)\b", paths):
        return "frontend"
    if re.search(r"\.(md|rst)\b", paths):
        return "writer"
    if re.search(r"\b(api|server|backend)\b|\.sql\b", paths):
        return "backend"
    return "implementer"


def inspect(plan):
    tasks = plan.get("tasks") if isinstance(plan, dict) else None
    if not isinstance(tasks, list) or not tasks:
        raise ValueError("expected a nonempty tasks array")
    graph = {}
    for t in tasks:
        if not isinstance(t, dict):
            raise ValueError("expected task object")
        for key in ("id", "goal", "role", "status"):
            value = t.get(key, "auto" if key == "role" else "pending" if key == "status" else "")
            if not isinstance(value, str) or not value.strip():
                raise ValueError(f"invalid {key}")
        name = t["id"]
        if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,63}", name) or name.lower() in graph:
            raise ValueError(f"invalid or duplicate ID {name}")
        for key in ("depends_on", "files"):
            values = t.get(key, [])
            if not isinstance(values, list) or any(not isinstance(x, str) for x in values):
                raise ValueError(f"{name}: expected string array {key}")
        if not t.get("files") or any(
            not p or Path(p).is_absolute() or ".." in Path(p).parts or
            str(Path(p)) != p or p == "." or p.lower().split("/")[0] in (".git", ".adlc")
            for p in t["files"]
        ):
            raise ValueError(f"{name}: use exact repository-relative files")
        if t.get("status", "pending") not in ("pending", "blocked", "review", "done", "failed", "conflict"):
            raise ValueError(f"{name}: invalid status")
        graph[name.lower()] = t
    by_id = {t["id"]: t for t in tasks}
    edges = {k: t.get("depends_on", []) for k, t in by_id.items()}
    unknown = {dep for deps in edges.values() for dep in deps} - by_id.keys()
    if unknown:
        raise ValueError(f"unknown dependency {sorted(unknown)}")
    order = list(graphlib.TopologicalSorter(edges).static_order())
    rows, done = [], 0
    for name in order:
        t = by_id[name]
        waiting = [dep for dep in edges[name] if by_id[dep].get("status") != "done"]
        status = t.get("status", "pending")
        if status == "done" and waiting:
            raise ValueError(f"{name}: done before prerequisites")
        done += status == "done"
        rows.append(dict(t, role=role(t), depends_on=edges[name], waiting_for=waiting,
                         status=("waiting" if waiting else "ready") if status == "pending" else status))
    return {"ok": True, "done": done, "total": len(rows), "tasks": rows}


def local_env():
    # Hooks and callers may export paths that redirect writes to the main index.
    excluded = {"GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
                "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_PREFIX"}
    return {k: v for k, v in os.environ.items() if k not in excluded}


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, env=local_env(), stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, check=True).stdout


def execute(task, root, base, worker, out, workdir, timeout):
    name = task["id"]
    tree = workdir / name
    result = {"status": "failed", "base": base}
    git(root, "worktree", "add", "--detach", str(tree), base)
    try:
        with (out / f"{name}.log").open("wb") as log:
            attempt = subprocess.run([worker], cwd=tree, env=local_env(), input=json.dumps(task).encode(),
                                     stdout=log, stderr=subprocess.STDOUT, timeout=timeout)
        if attempt.returncode:
            return dict(result, error=f"worker exited {attempt.returncode}")
        # Compare against the common snapshot, including any worker commits and new files.
        paths = set()
        for output in (git(tree, "diff", "--name-only", "--no-renames", "-z", base),
                       git(tree, "ls-files", "--others", "--exclude-standard", "-z")):
            paths.update(os.fsdecode(p) for p in output.split(b"\0") if p)
        if not paths or paths - set(task["files"]):
            return dict(result, error="no changes or files outside declared scope")
        git(tree, "--literal-pathspecs", "add", "-A", "--", *sorted(paths))
        exported = git(tree, "diff", "--cached", "--name-only", "--no-renames", "-z", base)
        staged = {os.fsdecode(path) for path in exported.split(b"\0") if path}
        if not staged or staged - set(task["files"]):
            return dict(result, error="staged changes outside declared scope")
        patch = git(tree, "diff", "--cached", "--no-ext-diff", "--no-textconv",
                    "--binary", "--no-renames", base)
        if not patch:
            return dict(result, error="empty patch")
        dest = out / f"{name}.patch"
        dest.write_bytes(patch)
        return {"status": "review", "base": base, "patch": str(dest.relative_to(root))}
    except subprocess.TimeoutExpired:
        return dict(result, error="worker timed out")
    finally:
        git(root, "worktree", "remove", "--force", str(tree))


def run(plan, args):
    root = Path.cwd()
    if git(root, "rev-parse", "--show-prefix").strip():
        raise ValueError("run from the repository root")
    worker = Path(args.worker).resolve(strict=True)
    if not worker.is_file() or not os.access(worker, os.X_OK):
        raise ValueError("worker must be an executable file")
    base = git(root, "rev-parse", "HEAD").decode().strip()
    ready = [t for t in inspect(plan)["tasks"] if t["status"] == "ready"]
    if not ready:
        raise ValueError("no ready tasks")
    parent = root / ".adlc" / "patches"
    if parent.resolve() != parent:
        raise ValueError("patch directory cannot be a symlink")
    parent.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(dir=parent))
    outcomes = {}
    with tempfile.TemporaryDirectory() as tmp, concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        jobs = {t["id"]: pool.submit(execute, t, root, base, str(worker), out, Path(tmp), args.timeout)
                for t in ready}
        for name, job in jobs.items():
            try:
                outcomes[name] = job.result()
            except (OSError, subprocess.CalledProcessError) as exc:
                outcomes[name] = {"status": "failed", "error": str(exc)}
    # Preserve both patches for review. Never select a winner automatically.
    owners = {}
    for t in ready:
        if "patch" in outcomes[t["id"]]:
            for path in t["files"]:
                owners.setdefault(path.casefold(), set()).add(t["id"])
    for names in owners.values():
        if len(names) > 1:
            for name in names:
                outcomes[name].update(status="conflict", error="overlapping scope " + ", ".join(sorted(names)))
    for task in plan["tasks"]:
        if task["id"] in outcomes:
            for key in ("patch", "base", "error"):
                task.pop(key, None)
            task.update(outcomes[task["id"]])
    report = inspect(plan)
    report.update(ok=all(v["status"] == "review" for v in outcomes.values()),
                  artifacts=str(out.relative_to(root)))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["status", "run"], default="status", nargs="?")
    parser.add_argument("--plan", type=Path, default=Path(".adlc/plan.json"))
    parser.add_argument("--worker", help="explicitly trusted local executable path")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--timeout", type=int, default=900)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    raw = args.plan.read_bytes()
    plan = json.loads(raw)
    if args.action == "run":
        if not args.worker or not 1 <= args.jobs <= 16 or args.timeout < 1 or args.plan.is_symlink():
            parser.error("run requires --worker, 1–16 jobs, positive timeout and regular plan")
        lock = args.plan.with_name(args.plan.name + ".lock")
        with lock.open("x") as output:
            replaced = False
            try:
                if raw != args.plan.read_bytes():
                    raise ValueError("plan changed before run")
                report = run(plan, args)
                if raw != args.plan.read_bytes():
                    raise ValueError(f"plan changed during run, inspect {report['artifacts']}")
                output.write(json.dumps(plan, indent=2, ensure_ascii=False) + "\n")
                output.flush()
                lock.replace(args.plan)
                replaced = True
            finally:
                if not replaced:
                    lock.unlink(missing_ok=True)
    else:
        report = inspect(plan)
    if args.json:
        print(json.dumps(report, ensure_ascii=False))
    else:
        print(f"{report['done']}/{report['total']} integrated")
        for t in report["tasks"]:
            deps = ", ".join(t["depends_on"]) or "-"
            print(t["id"], t["role"], t["status"], f"<- {deps}", t.get("patch", ""), t.get("error", ""))
        if "artifacts" in report:
            print("Artifacts", report["artifacts"])
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(2)
