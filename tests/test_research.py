import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "skill/adlc-loop/scripts/research.py"


class ResearchTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def run_cli(self, *args, code=0):
        run = subprocess.run([sys.executable, SCRIPT, "--offline", "--json", *args],
                             cwd=self.root, capture_output=True, text=True)
        self.assertEqual(run.returncode, code, run.stderr or run.stdout)
        return json.loads(run.stdout)

    def test_local_themes_and_conflicts(self):
        for name, value in [("a", 3), ("b", 4)]:
            (self.root / name).write_text(
                f"updated: 2020-01-01\nOrder retries\nClaim: limit={value}")
        result = self.run_cli("--question", "Order retries?", "--source", "a", "--source", "b")
        self.assertEqual(result["shared_themes"]["order"], ["a", "b"])
        self.assertEqual(result["conflicts"]["limit"], {"3": ["a"], "4": ["b"]})
        self.assertEqual(result["review_freshness"], ["a", "b"])
        lines = (self.root / ".adlc/research-history.tsv").read_text().splitlines()
        self.assertEqual(len(lines), 2)
        self.assertEqual(lines[0].split("\t")[1:], ["Order retries?", "a", "ok"])

    def test_cached_discovery(self):
        cache = self.root / ".adlc/research-cache"
        cache.mkdir(parents=True)
        endpoint = "https://en.wikipedia.org/w/api.php?action=opensearch&format=json&limit=3&search=test"
        url = "https://en.wikipedia.org/wiki/Test"
        for key, body in [(endpoint, json.dumps(["test", [], [], [url, "file:///etc/hosts"]])),
                          (url, "test discovery")]:
            (cache / hashlib.sha256(key.encode()).hexdigest()).write_text(body)
        data = self.run_cli("--question", "Test?", "--search", "test")
        self.assertEqual(len(data["sources"]), 1)
        self.assertTrue(data["sources"][0]["cached"])

    def test_partial_and_invalid(self):
        (self.root / "sample").write_text("hello")
        data = self.run_cli("--question", "Check", "--source", "sample",
                            "--source", "http://example.invalid",
                            "--source", "https://example.invalid", code=1)
        self.assertFalse(data["ok"])
        self.assertEqual([s["status"] for s in data["sources"]], ["ok", "error", "error"])

    def test_audit_excludes_raw_and_symlinks(self):
        for folder in ("projects", "topics", "raw"):
            page = self.root / folder / "test.md"
            page.parent.mkdir()
            page.write_text("same")
        os.symlink(self.root / "raw/test.md", self.root / "topics/link.md")
        data = self.run_cli("--audit-wiki", ".")
        self.assertEqual(data["duplicates"], [["projects/test.md", "topics/test.md"]])
        self.assertFalse((self.root / ".adlc").exists())

    def test_crossref_cached(self):
        cache = self.root / ".adlc/research-cache"
        cache.mkdir(parents=True)
        endpoint = "https://api.crossref.org/works?query=demo&rows=3"
        src = "https://api.crossref.org/works/10.1000/topic"
        data = {"message": {"items": [{"DOI": "10.1000/topic"}, {"DOI": "../../foo"}]}}
        for url, raw in [(endpoint, json.dumps(data)), (src, "Example metadata")]:
            (cache / hashlib.sha256(url.encode()).hexdigest()).write_text(raw)
        report = self.run_cli("--question", "topic", "--search", "demo", "--provider", "crossref")
        self.assertEqual([s["source"] for s in report["sources"]], [src])

    def test_citation_verification_and_ranking(self):
        (self.root / "a").write_text("intro")
        (self.root / "b").write_text("Refunds   are\nallowed.")
        args = ["--question", "Refunds", "--source", "a", "--source", "b"]
        report = self.run_cli(*args, "--cite", "b#quote=Refunds are allowed.")
        self.assertEqual(report["sources"][0]["source"], "b")
        self.assertTrue(report["sources"][0]["citations"][0]["matched"])
        self.run_cli(*args, "--cite", "a#quote=Refunds", code=1)
        self.run_cli(*args, "--cite", "unlisted#quote=Refunds", code=1)

    def comparison(self, sources, rows=None, criteria=None, code=0):
        if rows is None:
            rows = [dict(option=name, criterion="cost", value=price, source=sources[0],
                         quote=f"{name} cost {price}")
                    for name, price in [("Queue", "$2"), ("Stream", "$3")]]
        plan = dict(options=["Queue", "Stream"], criteria=criteria or ["cost"], evidence=rows)
        (self.root / "plan.json").write_text(json.dumps(plan))
        flags = [arg for src in sources for arg in ("--source", src)]
        return self.run_cli("--question", "Queue or Stream?", "--compare", "plan.json",
                            *flags, code=code)

    def test_compare_cached_evidence(self):
        cache = self.root / ".adlc/research-cache"
        cache.mkdir(parents=True)
        url = "https://example.invalid/price"
        (cache / hashlib.sha256(url.encode()).hexdigest()).write_text(
            "Price list\nQueue cost $2\nStream cost $3")
        result = self.comparison([url])
        self.assertTrue(result["sources"][0]["cached"])
        cells = result["comparison"]["cells"]
        self.assertEqual([cell["status"] for cell in cells], ["verified", "verified"])
        self.assertEqual(cells[1]["evidence"][0]["line"], 3)
        self.assertEqual(cells[1]["evidence"][0]["source"], url)
        self.assertFalse(self.comparison(["https://example.invalid/missing"], code=1)["ok"])

    def test_compare_uncited_conflicts(self):
        (self.root / "pricing").write_text("Queue cost $2\nStream cost $3")
        (self.root / "review").write_text("Claim: Queue.cost=$4\nQueue | cost | $5")
        result = self.comparison(["pricing", "review"], code=1)
        first, second = result["comparison"]["cells"]
        self.assertEqual(first["status"], "conflict")
        self.assertEqual(first["values"], ["$2", "$4", "$5"])
        self.assertEqual(second["status"], "verified")

    def test_compare_requires_coverage_and_rejects_partial_quotes(self):
        (self.root / "pricing").write_text("Queue cost $20\nStream cost $3")
        result = self.comparison(["pricing"], criteria=["cost", "latency"], code=1)
        self.assertEqual([cell["status"] for cell in result["comparison"]["cells"]],
                         ["unsupported", "missing", "verified", "missing"])

    def test_compare_no_implicit_reads_or_reassigned_quotes(self):
        (self.root / "pricing").write_text("Queue cost $2\nStream cost $3")
        rows = [dict(option="Queue", criterion="cost", source="pricing",
                     value="$3", quote="Stream cost $3"),
                dict(option="Stream", criterion="cost", source="unlisted",
                     value="$3", quote="Stream cost $3")]
        result = self.comparison(["pricing"], rows=rows, code=1)
        self.assertEqual([cell["status"] for cell in result["comparison"]["cells"]],
                         ["unsupported", "unsupported"])
