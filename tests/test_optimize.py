import json
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = (ROOT / "skill/adlc-loop/scripts/optimize.py").read_text()


class OptimizeTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve() / "project"
        shutil.copytree(ROOT / "examples/optimization", self.root)
        self.target = self.root / "original.md"
        self.original = self.target.read_bytes()
        self.model = shlex.join([sys.executable, "fixture.py"])

    def invoke(self, action, *args, code=0):
        if action == "compare":
            base = ["--cases", "golden.json", "--baseline", "original.md",
                    "--repeat", "1", "--model", "one=" + self.model]
        else:
            base = ["--target", "original.md"]
        result = subprocess.run([sys.executable, "-I", "-c", SCRIPT, action, *base, *args, "--json"],
                                capture_output=True, cwd=self.root)
        self.assertEqual(result.returncode, code, result.stderr)
        if code != 2:
            return json.loads(result.stdout)

    def test_generation_selection_and_rollback(self):
        report = self.invoke("compare", "--candidate", "candidate.md", "--auto",
                             "--model", "two=" + self.model + " --strict", "--holdout", "holdout.json")
        self.assertEqual(len(report["before"]), 2)
        self.assertEqual(self.target.read_bytes(), self.original)
        self.assertTrue(report["selected"].startswith(".adlc/candidates/"))
        self.invoke("apply")
        self.assertEqual(self.target.read_text().count("Preserve order IDs exactly."), 1)
        self.invoke("apply", code=2)
        self.invoke("rollback")
        self.assertEqual(self.target.read_bytes(), self.original)

    def test_no_regression_despite_net_gain(self):
        (self.root / "candidate.md").write_text("Preserve order IDs exactly.")
        report = self.invoke("compare", "--candidate", "candidate.md", code=1)
        self.assertGreater(report["candidates"][0]["gain"], 0)
        self.assertTrue(report["candidates"][0]["regressed"])
        self.invoke("apply", code=2)
        self.assertEqual(self.target.read_bytes(), self.original)

    def test_changed_files_block_updates(self):
        report = self.invoke("compare", "--auto")
        candidate = self.root / report["selected"]
        good = candidate.read_bytes()
        candidate.write_text("modified")
        self.invoke("apply", code=2)
        candidate.write_bytes(good)
        self.invoke("apply")
        self.target.write_text("later change")
        self.invoke("rollback", code=2)
        self.assertEqual(self.target.read_text(), "later change")

    def test_refuse_links_and_bad_runner(self):
        (self.root / ".adlc").symlink_to(self.root.parent, target_is_directory=True)
        self.invoke("compare", "--auto", code=2)
        self.assertFalse((self.root.parent / "candidates").exists())
        self.invoke("compare", "--model", "two=does-not-exist-1234", "--auto", code=2)


if __name__ == "__main__":
    unittest.main()
