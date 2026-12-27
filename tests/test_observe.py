import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/observe.py"


class ObserveTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def run_event(self, rows, code=0, prices=None):
        args = [sys.executable, "-I", str(SCRIPT), "--import", "source", "--json"]
        (self.root/"source").write_text("\n".join(map(json.dumps, rows)))
        if prices:
            (self.root/"rates").write_text(json.dumps(prices))
            args += ["--prices", "rates"]
        result = subprocess.run(args, cwd=self.root, capture_output=True, text=True)
        self.assertEqual(result.returncode, code, result.stderr)
        if not code:
            return json.loads(result.stdout)

    def test_counts_and_redaction(self):
        row = dict(kind="usage", release="1", id="abc", agent="ci", model="mock",
                   stage="review", input_tokens=50, output_tokens=10, latency_ms=5, prompt="private")
        self.assertEqual(self.run_event([row])["unpriced"], 1)
        r = self.run_event([row], prices={"mock":{"input":1, "output":5}})
        self.assertEqual(r["calls"], 1)
        self.assertEqual(r["priced_usd"], "0.0001")
        self.assertNotIn("private", (self.root/".adlc/events.jsonl").read_text())
        self.run_event([dict(row, input_tokens=8)], 2)

    def test_incident_round_trip(self):
        event = dict(kind="incident", release="1", id="A", topic="empty", severity="high")
        self.assertEqual(len(self.run_event([event])["open"]), 1)
        done = dict(kind="resolved", release="2", id="A", check="AC1")
        self.assertEqual(self.run_event([done])["open"], [])
        self.assertEqual(self.run_event([event, done])["resolved"], 1)

    def test_bad_batch_never_persists(self):
        self.run_event([dict(kind="feedback",release="1",id="A",topic="slow",severity="low"),
                        dict(kind="resolved",release="1",id="B",check="AC2")], 2)
        self.assertFalse((self.root/".adlc/events.jsonl").exists())
