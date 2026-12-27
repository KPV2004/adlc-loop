import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from argparse import Namespace

script = Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/memory.py"
spec = importlib.util.spec_from_file_location("memory", script)
memory = importlib.util.module_from_spec(spec)
spec.loader.exec_module(memory)


class MemoryTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(tmp.name)
        self.args = Namespace(query="order", source=[Path("memo")], wiki=None,
                              ollama=False, budget=100)
        Path("memo").write_text("Order approved\nOrder approved\nNothing relevant")

    def test_budget_dedup_decay(self):
        Path("topics").mkdir()
        Path("topics/old.md").write_text("updated: 2001-01-01\nOrder old")
        self.args.wiki = Path(".")
        report = memory.retrieve(self.args)
        self.assertEqual(report["duplicates_removed"], 1)
        self.assertEqual(report["matches"][0]["source"], "memo")
        self.args.budget = 7
        self.assertLessEqual(memory.retrieve(self.args)["estimated_tokens"], 7)

    def test_semantic_selection_and_cache(self):
        self.args.ollama = True
        Path("memo").write_text("Purchase\nSale")
        with patch.object(memory, "embed", side_effect=lambda ts: [[1., 0.]] * len(ts)) as model:
            report = memory.retrieve(self.args)
            self.assertEqual(report["mode"], "hybrid")
            self.assertEqual(report["duplicates_removed"], 1)
            self.assertEqual(memory.retrieve(self.args)["cache_hits"], 3)
            model.assert_called_once()

    def test_model_fallback(self):
        self.args.ollama = True
        with patch.object(memory, "embed", side_effect=OSError("offline")):
            result = memory.retrieve(self.args)
        self.assertEqual(result["mode"], "lexical")
        self.assertTrue(result["warnings"])
