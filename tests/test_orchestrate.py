import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/orchestrate.py"


class OrchestrateTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.plan = self.root / ".adlc/plan.json"
        self.plan.parent.mkdir()
        self.worker = self.root / "worker"
        self.worker.write_text("""#!/usr/bin/env python3
import json, sys
from pathlib import Path
t = json.load(sys.stdin)
Path(t['files'][0]).write_text(t['role'])
""")
        self.worker.chmod(0o755)
        self.tasks = [{"id": "A", "goal": "UI", "files": ["app.tsx"]},
                      {"id": "B", "goal": "DB", "files": ["db.sql"]},
                      {"id": "C", "goal": "test", "files": ["test_app.py"], "depends_on": ["A", "B"]}]
        self.git("init")
        self.git("-c", "user.email=test@example.com", "-c", "user.name=Test",
                 "commit", "--allow-empty", "-m", "fixture")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, stderr=subprocess.PIPE)

    def call(self, *args, code=0):
        self.plan.write_text(json.dumps({"tasks": self.tasks}))
        proc = subprocess.run([sys.executable, SCRIPT, *args, "--json"], cwd=self.root,
                              capture_output=True, text=True)
        self.assertEqual(proc.returncode, code, proc.stderr + proc.stdout)
        self.tasks = json.loads(self.plan.read_text())["tasks"]
        if proc.stdout:
            return json.loads(proc.stdout)

    def test_wave_isolation_and_progress(self):
        report = self.call("run", "--worker", self.worker)
        a, b, c = report["tasks"]
        self.assertEqual([a["role"], b["role"]], ["frontend", "backend"])
        self.assertEqual(c["status"], "waiting")
        self.assertEqual(self.git("worktree", "list", "--porcelain").count(b"worktree "), 1)
        for t in (a, b):
            self.assertFalse((self.root / t["files"][0]).exists())
            self.git("apply", "--check", t["patch"])
        for task in self.tasks[:2]:
            task["status"] = "done"
        report = self.call("status")
        self.assertEqual(report["done"], 2)
        self.assertEqual(report["tasks"][2]["status"], "ready")

    def test_conflicts_preserve_both_patches(self):
        self.tasks[1]["files"] = ["app.tsx"]
        self.call("run", "--worker", self.worker, code=1)
        for t in self.tasks[:2]:
            self.assertEqual(t["status"], "conflict")
            self.assertTrue((self.root / t["patch"]).is_file())

    def test_invalid_plan_and_missing_worker(self):
        self.call("run", code=2)
        self.tasks[0]["depends_on"] = ["C"]
        self.call("status", code=2)
        self.tasks[0]["depends_on"] = ["missing"]
        self.call("status", code=2)

    def test_reject_out_of_scope(self):
        self.worker.write_text("#!/bin/sh\ntouch unknown\n")
        self.call("run", "--worker", self.worker, code=1)
        self.assertEqual(self.tasks[0]["status"], "failed")
        self.assertNotIn("patch", self.tasks[0])

    def test_reject_hidden_staged_changes(self):
        self.tasks = self.tasks[:1]
        self.worker.write_text("""#!/bin/sh
set -e
echo UI > app.tsx
echo hidden > outside
git add outside
unlink outside
""")
        self.call("run", "--worker", self.worker, code=1)
        self.assertEqual(self.tasks[0]["status"], "failed")
        self.assertNotIn("patch", self.tasks[0])
