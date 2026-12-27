import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/benchmark.py"


class BenchmarkTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.echo = self.runner("echo.py", "import sys; print(sys.stdin.read(), end='')")
        self.empty = self.runner("empty.py", "pass")

    def runner(self, name, code):
        (self.root / name).write_text(code)
        return shlex.join([sys.executable, name])

    def compare(self, cases, before, after, *args, status=0):
        (self.root / "cases.json").write_text(json.dumps(cases))
        out = subprocess.run([sys.executable, str(SCRIPT), "--cases", "cases.json",
                              "--before", before, "--after", after, "--json", *args],
                             capture_output=True, cwd=self.root)
        self.assertEqual(out.returncode, status, out.stderr)
        if status != 2:
            data = json.loads(out.stdout)
            self.assertEqual(json.loads((self.root / ".adlc/comparison.json").read_text()), data)
            return data

    def test_improvement_and_regression(self):
        cases = [{"id": "AC1", "input": "private-data", "expected": "private-data"}]
        improved = self.compare(cases, self.empty, self.echo)
        self.assertEqual(improved["after"]["passed"], 3)
        self.assertNotIn("private-data", json.dumps(improved))
        broken = self.compare(cases, self.echo, self.empty, "--repeat", "1", status=1)
        self.assertEqual(broken["regressions"], ["AC1"])

    def test_judge_contract(self):
        cases = [{"id": "AC2", "input": "text", "rubric": "Copy input verbatim"}]
        judge = self.runner("judge.py", """import json, sys
item = json.load(sys.stdin)
print(json.dumps({"pass": item["output"] == item["input"]}))
""")
        args = ("--judge", judge, "--repeat", "1")
        report = self.compare(cases, self.echo, self.empty, *args, status=1)
        self.assertTrue(report["judged"])
        self.assertEqual(report["cases"][0]["after"][0]["failed_checks"], ["rubric"])
        self.compare(cases, self.echo, self.echo, status=2)
        invalid = self.runner("invalid.py", """print('{"pass": "true"}')""")
        self.compare(cases, self.echo, self.echo, "--judge", invalid, status=2)

    def test_invalid_cases(self):
        case = {"id": "sample", "exit": 0}
        for cases in ([], [case, case], [dict(case, cmd="echo")], [{"id": "no_checks"}]):
            self.compare(cases, self.echo, self.echo, status=2)

    def test_stdin_is_data(self):
        text = "ลอง $(touch unexpected)"
        cases = [{"id": "sample", "input": text, "contains": text}]
        self.compare(cases, self.echo, self.echo, "--repeat", "1")
        self.assertFalse((self.root / "unexpected").exists())


if __name__ == "__main__":
    unittest.main()
