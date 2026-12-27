"""Bounded evidence collection. Input text is data, never executable instructions."""
import argparse
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from hashlib import sha256
from html.parser import HTMLParser
from http.client import HTTPSConnection, HTTPException
import ipaddress
import json
import os
from pathlib import Path
import re
import socket
import time
from urllib.parse import quote, urlencode, urlsplit

LIMIT = 2_000_000
ROOT = Path(".adlc")
ERRORS = (ValueError, OSError, HTTPException, RecursionError)


class Reader(HTMLParser):
    def __init__(self):
        super().__init__()
        self.parts = []
        self.hidden = 0

    def handle_starttag(self, tag, attrs):
        if tag in {"style", "script"}:
            self.hidden += 1
        elif tag in {"p", "li", "br", "h1", "h2", "h3", "tr", "div"}:
            self.parts.append("\n")

    def handle_endtag(self, tag):
        if tag in {"style", "script"}:
            self.hidden = max(0, self.hidden - 1)

    def handle_data(self, data):
        if not self.hidden:
            self.parts.append(data)


def bounded(stream):
    data = stream.read(LIMIT + 1)
    if len(data) > LIMIT or b"\x00" in data:
        raise ValueError("oversized or binary source")
    return data.decode("utf-8-sig")


def local(path):
    if not path.is_file() or path.is_symlink():
        raise ValueError("expected a regular file")
    with path.open("rb") as stream:
        return bounded(stream)


def fetch(url, offline):
    parsed = urlsplit(url)
    host = parsed.hostname
    if (parsed.scheme != "https" or not host or parsed.username is not None
            or parsed.port not in (443, None) or not host.isascii()):
        raise ValueError("only public HTTPS on port 443 is supported")
    cache = ROOT / "research-cache"
    if cache.is_symlink():
        raise ValueError("unexpected cache symlink")
    key = cache / sha256(url.encode()).hexdigest()
    if offline:
        return local(key)
    # Connect to the exact validated public address. TLS still validates the hostname.
    addresses = socket.getaddrinfo(host, 443, type=socket.SOCK_STREAM)
    address = next((ip[0] for *_, ip in addresses
                    if ipaddress.ip_address(ip[0]).is_global
                    and not ipaddress.ip_address(ip[0]).is_multicast), None)
    if not address:
        raise ValueError("nonpublic destination")
    client = HTTPSConnection(host, timeout=10)
    client._create_connection = lambda _, timeout, source: socket.create_connection(
        (address, 443), timeout, source)
    target = (parsed.path or "/") + (("?" + parsed.query) if parsed.query else "")
    try:
        client.request("GET", target, headers={"User-Agent": "ADLCResearch/0.5 (https://github.com/KPV2004/adlc-loop)"})
        res = client.getresponse()
        if res.status != 200:
            raise ValueError(f"HTTP {res.status}, supply the final URL directly")
        body = bounded(res)
        if res.headers.get_content_type() == "text/html":
            parser = Reader()
            parser.feed(body)
            body = "".join(parser.parts)
    finally:
        client.close()
    cache.mkdir(parents=True, exist_ok=True, mode=0o700)
    if key.is_symlink():
        raise ValueError("unexpected cache entry")
    key.write_text(body, encoding="utf-8")
    return body


def discover(query, offline, provider):
    if provider == "crossref":
        endpoint = "https://api.crossref.org/works?" + urlencode({"query": query, "rows": 3})
        data = json.loads(fetch(endpoint, offline))
        message = data.get("message") if isinstance(data, dict) else None
        items = message.get("items") if isinstance(message, dict) else None
        if not isinstance(items, list):
            raise ValueError("unexpected Crossref response")
        return ["https://api.crossref.org/works/" + quote(item["DOI"], safe="/")
                for item in items[:3] if isinstance(item, dict)
                and isinstance(item.get("DOI"), str)
                and re.fullmatch(r"10[.]\d{4,9}/[^\s]+", item["DOI"])]
    endpoint = "https://en.wikipedia.org/w/api.php?" + urlencode({
        "action": "opensearch", "format": "json", "limit": 3, "search": query})
    data = json.loads(fetch(endpoint, offline))
    if not isinstance(data, list) or len(data) != 4 or not isinstance(data[3], list):
        raise ValueError("unexpected discovery response")
    return [url for url in data[3][:3] if isinstance(url, str)
            and url.startswith("https://en.wikipedia.org/wiki/")]


def tokens(text):
    return set(re.findall(r"[\w-]{3,}", text.casefold())) - {
        "are", "the", "which", "how", "why", "does", "for", "and", "what",
        "this", "that", "with", "title", "updated", "type", "tags", "can"}


def analyze(src, body, question, stale_days):
    lines = [line.strip() for line in body.splitlines() if line.strip()]
    if not lines:
        raise ValueError("empty source")
    updated = re.search(r"(?im)^updated:\s*(\d{4}-\d{2}-\d{2})\b", body[:2048])
    freshness = "unknown"
    if updated:
        age = (date.today() - date.fromisoformat(updated[1])).days
        freshness = "future" if age < 0 else "stale" if age > stale_days else "recent"
    terms = tokens(question)
    snippets = sorted(lines, key=lambda s: -len(tokens(s) & terms))[:3]
    claims = {}
    for line in lines:
        match = re.fullmatch(r"(?i)(?:- )?claim:\s*([\w. -]{1,80})=\s*(.{1,200})", line)
        if match:
            claims[match[1].strip().casefold()] = match[2].strip()
    return dict(source=src, freshness=freshness, updated=updated[1] if updated else None,
                digest=sha256(" ".join(lines).encode()).hexdigest(),
                themes=sorted(terms & tokens(body)), claims=claims,
                excerpts=[s[:240] for s in snippets], status="ok")


def comparison_plan(path):
    plan = json.loads(local(path))
    if not isinstance(plan, dict) or set(plan) != {"options", "criteria", "evidence"}:
        raise ValueError("expected options, criteria and evidence")
    for name, minimum in [("options", 2), ("criteria", 1)]:
        labels = plan[name]
        if (not isinstance(labels, list) or not minimum <= len(labels) <= 24
                or any(not isinstance(v, str) or not v.strip() or len(v) > 80
                       or v != " ".join(v.split()) for v in labels)
                or len(set(v.casefold() for v in labels)) != len(labels)):
            raise ValueError(f"invalid {name} labels")
    evidence = plan["evidence"]
    if not isinstance(evidence, list) or len(evidence) > 1024:
        raise ValueError("expected at most 1024 evidence rows")
    for row in evidence:
        if (not isinstance(row, dict)
                or set(row) != {"option", "criterion", "source", "quote", "value"}
                or any(not isinstance(v, str) or not v.strip() or len(v) > 2048
                       for v in row.values())
                or row["option"] not in plan["options"]
                or row["criterion"] not in plan["criteria"]):
            raise ValueError("invalid comparison evidence row")
    return plan


def statements(body, plan):
    """Bind a value to one named cell on a complete line, including uncited conflicts."""
    lookup = {}
    for option in plan["options"]:
        for criterion in plan["criteria"]:
            for prefix in (f"{option} {criterion} ", f"{option} | {criterion} | ",
                           f"Claim: {option}.{criterion}="):
                if prefix.casefold() in lookup:
                    raise ValueError("ambiguous comparison labels, use distinct names")
                lookup[prefix.casefold()] = (option, criterion)
    found = []
    for number, line in enumerate(body.splitlines(), 1):
        text = " ".join(line.split())
        if not text or len(text) > 2048:
            continue
        matchable = text[2:] if text.startswith("- ") else text
        # Prefer the longest prefix for nested criterion names.
        offsets = [i + 1 for i, ch in enumerate(matchable[:180]) if ch in " ="]
        for end in reversed(offsets):
            cell = lookup.get(matchable[:end].casefold())
            if cell and matchable[end:].strip():
                found.append(dict(option=cell[0], criterion=cell[1], line=number,
                                  value=matchable[end:].strip(), quote=text))
                break
        if len(found) > 2048:
            raise ValueError("too many comparison statements")
    return found


def compare(plan, results):
    observed = defaultdict(list)
    for item in results:
        for statement in item.pop("statements", []):
            key = (statement["option"], statement["criterion"])
            observed[key].append(dict(source=item["source"], **statement))
    cells = []
    for option in plan["options"]:
        for criterion in plan["criteria"]:
            wanted = [row for row in plan["evidence"]
                      if row["option"] == option and row["criterion"] == criterion]
            evidence = observed[option, criterion]
            values = sorted({s["value"] for s in evidence})
            invalid = [row for row in wanted if not any(
                row["source"] == s["source"] and row["value"] == s["value"]
                and " ".join(row["quote"].split()) == s["quote"] for s in evidence)]
            status = "verified"
            if len(values) > 1:
                status = "conflict"
            elif not wanted:
                status = "missing"
            elif invalid or not values or values[0].casefold() in {"unknown", "pending", "tbd", "?", "unverified"}:
                status = "unsupported"
            cells.append(dict(option=option, criterion=criterion, status=status,
                              values=values, evidence=evidence, unsupported=invalid))
    return {"options": plan["options"], "criteria": plan["criteria"], "cells": cells}


def collect(src, args):
    try:
        remote = not args.audit_wiki and "://" in src
        body = fetch(src, args.offline) if remote else local(Path(src))
        result = analyze(src, body, args.question or "", args.stale_days)
        result["origin"] = ("local" if not remote else "designated" if
                            urlsplit(src).hostname in args.official_host else "external")
        result["cached"] = remote and args.offline
        if args.plan:
            result["statements"] = statements(body, args.plan)
        result["rank_score"] = (len(result["themes"]) * 4 +
                                2 * (result["origin"] == "designated") +
                                int(result["freshness"] == "recent") -
                                int(result["freshness"] in {"stale", "future"}))
        if src in args.citations:
            normalized = " ".join(body.split())
            result["citations"] = [{"quote": q, "matched": q in normalized}
                                   for q in args.citations[src]]
        return result
    except ERRORS as exc:
        return dict(source=src, status="error", error=str(exc))


def synthesize(results):
    duplicates, themes, claims = defaultdict(list), defaultdict(list), {}
    for item in results:
        if item["status"] != "ok":
            continue
        src = item["source"]
        duplicates[item["digest"]].append(src)
        for term in item["themes"]:
            themes[term].append(src)
        for key, value in item["claims"].items():
            claims.setdefault(key, {}).setdefault(value, []).append(src)
    return dict(duplicates=[paths for paths in duplicates.values() if len(paths) > 1],
                shared_themes={k: v for k, v in themes.items() if len(v) > 1},
                conflicts={k: v for k, v in claims.items() if len(v) > 1},
                review_freshness=[i["source"] for i in results
                                  if i.get("freshness") in {"future", "stale", "unknown"}])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--question")
    p.add_argument("--compare", type=Path, help="comparison plan JSON, with explicit sources")
    p.add_argument("--source", action="append", default=[])
    p.add_argument("--search", help="public query for discovery")
    p.add_argument("--provider", choices=["wikipedia", "crossref"], default="wikipedia")
    p.add_argument("--cite", action="append", default=[], metavar="SOURCE#quote=TEXT")
    p.add_argument("--official-host", action="append", default=[])
    p.add_argument("--offline", action="store_true")
    p.add_argument("--audit-wiki", type=Path)
    p.add_argument("--stale-days", type=int, default=180)
    p.add_argument("--json", action="store_true")
    args = p.parse_args()
    if args.stale_days < 0 or ROOT.is_symlink():
        p.error("invalid freshness window or unsafe .adlc directory")
    args.plan = None
    if args.compare:
        if args.audit_wiki:
            p.error("comparison requires a research question")
        try:
            args.plan = comparison_plan(args.compare)
        except ERRORS as exc:
            p.error(str(exc))
    args.citations = defaultdict(list)
    for raw in args.cite:
        source, _, fragment = raw.partition("#quote=")
        if not source or not fragment.strip() or args.audit_wiki:
            p.error("provide --cite SOURCE#quote=TEXT with a research question")
        args.citations[source].append(" ".join(fragment.split()))
    sources = args.source
    errors = []
    if args.audit_wiki:
        if args.source or args.search or args.audit_wiki.is_symlink():
            p.error("audit requires a local wiki directory only")
        for area in ("projects", "topics"):
            folder = args.audit_wiki / area
            if not folder.is_symlink():
                sources.extend(str(path) for path in sorted(folder.glob("*.md"))
                               if path.is_file() and not path.is_symlink())
    else:
        if not args.question or len(sources) > 24:
            p.error("provide a question and at most 24 sources")
        if args.search:
            try:
                sources.extend(discover(args.search, args.offline, args.provider))
            except ERRORS as exc:
                errors.append(str(exc))
    if not sources and not errors:
        errors.append("no sources found")
    if any("://" in src and "@" in src.split("://", 1)[1].split("/")[0] for src in sources):
        p.error("credential-bearing URLs are unsupported")
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(lambda src: collect(src, args), dict.fromkeys(sources)))
    if not args.audit_wiki:
        results.sort(key=lambda item: -item.get("rank_score", -2))
    for src in args.citations:
        item = next((item for item in results if item["source"] == src), {})
        if not item.get("citations") or not all(c["matched"] for c in item["citations"]):
            errors.append("citation missing or unsupported by supplied sources")
    report = synthesize(results)
    if args.plan:
        report["comparison"] = compare(args.plan, results)
        for cell in report["comparison"]["cells"]:
            if cell["status"] != "verified":
                errors.append(f"{cell['option']} / {cell['criterion']} {cell['status']}")
    ok = not errors and all(item["status"] == "ok" for item in results)
    report.update(ok=ok, errors=errors, sources=results, question=args.question)
    if not args.audit_wiki:
        ROOT.mkdir(exist_ok=True)
        history = ROOT / "research-history.tsv"
        if history.is_symlink():
            p.error("unexpected history symlink")
        with history.open("a", encoding="utf-8") as out:
            for item in results:
                fields = [str(int(time.time())), args.question, item["source"].split("?")[0], item["status"]]
                print(*(" ".join(f.split()) for f in fields), sep="\t", file=out)
    print(json.dumps(report, ensure_ascii=False, indent=None if args.json else 2))
    return 0 if ok else 1


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except OSError as exc:
        raise SystemExit(f"research error: {exc}")
