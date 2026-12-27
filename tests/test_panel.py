import importlib.util
import io
import json
from pathlib import Path
import threading
import unittest
from unittest import mock

spec = importlib.util.spec_from_file_location("panel", Path(__file__).resolve().parents[1] /
                                             "skill/adlc-loop/scripts/panel.py")
panel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(panel)


class PanelTests(unittest.TestCase):
    def test_three_parallel_reviews_then_synthesis(self):
        barrier = threading.Barrier(3, timeout=5)
        jobs = [{"role": r, "goal": r} for r in ["product", "technical", "architecture"]]
        report = {"ok": True, "question": "test", "sources": [{"source": "a", "excerpts": ["one"]}],
                  "conflicts": {"a": ["old", "new"]}}

        def generate(_args, instruction, data, schema):
            if "reviews" in data:
                self.assertEqual([r["role"] for r in data["reviews"]], [r["role"] for r in jobs])
                return {"proposal": "validate"}
            barrier.wait()
            return {"source_id": "S1"}

        with mock.patch.dict(panel.os.environ, ADLC_RESEARCH_PLAN=json.dumps({"spawn": jobs})), \
             mock.patch("sys.argv", ["panel", "--model", "local"]), \
             mock.patch("sys.stdin", io.StringIO(json.dumps(report))), \
             mock.patch("sys.stdout", new_callable=io.StringIO) as out, \
             mock.patch.object(panel, "generate", side_effect=generate):
            panel.main()
            result = json.loads(out.getvalue())
        self.assertEqual(result["conflicts"], report["conflicts"])
        self.assertTrue(result["requires_review"])

    def test_reject_string_judge_verdict(self):
        with mock.patch.object(panel.http.client, "HTTPConnection") as connection:
            response = connection.return_value.getresponse.return_value
            response.status = 200
            response.read.return_value = json.dumps({"response": '{"pass":"yes"}'})
            with self.assertRaises(ValueError):
                panel.generate(mock.Mock(model="local"), "evaluate", {}, panel.fields("pass"))
