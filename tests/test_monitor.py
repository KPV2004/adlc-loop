import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = (Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/monitor.py").read_text()


def sample(number, probe=None, topic="checkout", release="v1"):
    return dict(id=f"private-sample-{number}", release=release, topic=topic,
                status="ok" if probe else "error", check=probe, details="never-store-this")


class MonitorTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.state = self.root / ".adlc"
        self.source = self.root / "health.jsonl"

    def invoke(self, rows, *options, code=0):
        self.source.write_text("".join(json.dumps(row) + "\n" for row in rows))
        result = subprocess.run([sys.executable, "-I", "-c", SCRIPT, "--source", self.source.name,
                                 "--json", *options], cwd=self.root, capture_output=True)
        self.assertEqual(result.returncode, code, result.stderr)
        self.assertNotIn(b"never-store-this", result.stderr)
        if code == 0:
            return json.loads(result.stdout)

    def test_truncation_rolls_back(self):
        self.source.write_text(json.dumps(sample(1)) + "\n")
        prep = "import os,types; os.fstat=lambda fd:types.SimpleNamespace(st_size=99999)\n"
        result = subprocess.run([sys.executable, "-I", "-c", prep + SCRIPT, "--source", self.source.name],
                                cwd=self.root, capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 2)
        self.assertIn(b"truncated", result.stderr)
        self.assertEqual(self.invoke([sample(1)])["accepted"], 1)

    def events(self):
        return [json.loads(row) for row in (self.state / "monitor.jsonl").read_text().splitlines()]

    def test_dedup_recovery_and_reopening(self):
        rows = [sample(1), sample(1), sample(2), sample(3), sample(4)]
        result = self.invoke(rows, "--watch", "2", "--interval", "0.01")
        self.assertEqual((result["accepted"], result["emitted"], result["open"]), (4, 1, 1))
        self.assertEqual(self.invoke(rows)["accepted"], 0)
        self.assertEqual(self.invoke([sample(5, "probe"), sample(6, "other")])["open"], 1)
        result = self.invoke([sample(7, "other"), sample(8), sample(9), sample(10)])
        self.assertEqual((result["open"], result["emitted"]), (1, 2))
        first, resolved, second = self.events()
        self.assertEqual(first["kind"], "incident")
        self.assertEqual(set(first), {"id", "kind", "topic", "release", "severity"})
        self.assertEqual(resolved, dict(kind="resolved", release="v1", id=first["id"], check="other"))
        self.assertNotEqual(first["id"], second["id"])
        plan = json.loads((self.state / "regression-plan.json").read_text())["cases"]
        self.assertEqual([item["status"] for item in plan], ["recovered", "open"])
        for file in self.state.iterdir():
            self.assertNotIn(b"never-store-this", file.read_bytes())
            self.assertNotIn(b"private-sample-", file.read_bytes())

    def test_isolation_reset_and_severity(self):
        rows = [sample(1), sample(2, topic="stock"), sample(3, release="v2"),
                sample(4, "probe"), sample(5)]
        self.assertEqual(self.invoke(rows, "--threshold", "2")["open"], 0)
        self.invoke([sample(6, topic="stock")], "--threshold", "2", "--severity", "low")
        event, = self.events()
        self.assertEqual((event["topic"], event["severity"]), ("stock", "low"))

    def test_invalid_and_conflicting_rows_are_atomic(self):
        for invalid in [sample(1, "probe"), dict(sample(2), status="ok"),
                        sample(3, topic="unsafe topic"), {}, None]:
            self.invoke([sample(1), invalid], "--threshold", "1", code=2)
        self.assertEqual(self.invoke([sample(1)])["accepted"], 1)
        self.assertFalse(self.events())
        self.invoke([sample(1)], "--watch", "0", code=2)

    def test_exports_rebuild_and_reject_links(self):
        self.invoke([sample(1)], "--threshold", "1")
        original = self.events()
        output = self.state / "monitor.jsonl"
        output.unlink()
        self.invoke([])
        self.assertEqual(self.events(), original)
        output.unlink()
        output.symlink_to(self.source)
        self.invoke([sample(2)], code=2)


if __name__ == "__main__":
    unittest.main()
