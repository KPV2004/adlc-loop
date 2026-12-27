"""Retrieve compact cited excerpts locally. Only --ollama contacts a loopback service."""
import argparse
from datetime import date
from hashlib import sha256
from http.client import HTTPConnection, HTTPException
import json
import math
from pathlib import Path
import re
import sys
import unicodedata

MODEL = "bge-m3"
CACHE = Path(".adlc/memory-cache")
LIMIT = 2_000_000


def units(text):
    # Approximately 3 ASCII characters per token, conservative for non-ASCII text.
    return (len(text.encode()) + 2) // 3


def words(text):
    return set(re.findall(r"[\w]+", unicodedata.normalize("NFKC", text).casefold()))


def chunks(path, query):
    if path.is_symlink() or not path.is_file() or path.stat().st_size > LIMIT:
        raise ValueError(f"expected a regular text file of at most {LIMIT} bytes: {path}")
    text = path.read_text(encoding="utf-8-sig")
    if "\0" in text:
        raise ValueError(f"binary source: {path}")
    match = re.search(r"(?im)^updated:\s*(\d{4}-\d{2}-\d{2})\b", text[:2048])
    age = (date.today() - date.fromisoformat(match[1])).days if match else None
    for line_no, raw in enumerate(text.splitlines(), 1):
        line = " ".join(raw.split())
        if not line or line in {"---", "```"}:
            continue
        for i in range(0, len(line), 480):
            excerpt = line[i:i + 480]
            found = words(excerpt) & query
            yield {"source": str(path), "line": line_no, "excerpt": excerpt,
                   "age_days": age, "lexical": len(found) / len(query)}


def normalize(vector):
    if not isinstance(vector, list) or not vector or len(vector) > 4096:
        raise ValueError("invalid embedding size")
    if any(type(v) not in (float, int) for v in vector):
        raise ValueError("invalid embedding coordinate")
    norm = math.sqrt(sum(x * x for x in vector))
    if not math.isfinite(norm) or not norm:
        raise ValueError("invalid vector norm")
    return [x / norm for x in vector]


def embed(texts):
    client = HTTPConnection("127.0.0.1", 11434, timeout=15)
    try:
        client.request("POST", "/api/embed", json.dumps({"model": MODEL, "input": texts}),
                       {"Content-Type": "application/json"})
        response = client.getresponse()
        if response.status != 200:
            raise ValueError(f"Ollama returned HTTP {response.status}")
        result = json.loads(response.read(4_000_000))
        vectors = result.get("embeddings") if isinstance(result, dict) else None
        if not isinstance(vectors, list) or len(vectors) != len(texts):
            raise ValueError("invalid Ollama batch")
        return list(map(normalize, vectors))
    finally:
        client.close()


def embeddings(texts):
    if CACHE.parent.is_symlink() or CACHE.is_symlink():
        raise ValueError("unexpected cache symlink")
    CACHE.mkdir(parents=True, exist_ok=True, mode=0o700)
    vectors, missing = {}, []
    for text in dict.fromkeys(texts):
        key = sha256((MODEL + "\0" + text).encode()).hexdigest()
        path = CACHE / key
        if path.is_symlink():
            raise ValueError("unexpected cache entry")
        if path.is_file() and path.stat().st_size < LIMIT:
            vectors[text] = normalize(json.loads(path.read_text(encoding="utf-8")))
        else:
            missing.append((text, path))
    hits = len(vectors)
    for start in range(0, len(missing), 32):
        batch = missing[start:start + 32]
        for (text, path), vector in zip(batch, embed([t for t, _ in batch])):
            vectors[text] = vector
            path.write_text(json.dumps(vector), encoding="utf-8")
    if len({len(v) for v in vectors.values()}) != 1:
        raise ValueError("inconsistent dimensions, refresh embedding cache")
    return vectors, hits


def cosine(x, y):
    return sum(a * b for a, b in zip(x, y))


def retrieve(args):
    paths = list(args.source)
    if args.wiki or not paths:
        root = args.wiki or Path.home() / "wiki/wiki"
        if root.is_symlink() or not root.is_dir():
            raise ValueError("invalid wiki directory")
        for area in ("topics", "projects"):
            folder = root / area
            if not folder.is_symlink():
                paths.extend(p for p in sorted(folder.glob("*.md")) if not p.is_symlink())
    terms = words(args.query)
    if not terms or args.budget <= 0 or args.budget > 100000 or not paths:
        raise ValueError("expected query terms, sources and budget between 1 and 100000")
    rows = []
    for path in dict.fromkeys(paths):
        for row in chunks(path, terms):
            if args.ollama or row["lexical"]:
                rows.append(row)
            if len(rows) > 20000:
                raise ValueError("too many excerpts, narrow the sources")
    rows.sort(key=lambda r: -r["lexical"])
    clipped = args.ollama and len(rows) > 1024
    vectors, hits, warnings = {}, 0, []
    if args.ollama:
        try:
            vectors, hits = embeddings([args.query] + [r["excerpt"] for r in rows[:1024]])
            rows = rows[:1024]
        except (OSError, ValueError, HTTPException, OverflowError, RecursionError) as exc:
            warnings.append(f"semantic retrieval unavailable, lexical fallback: {exc}")
    ranked = []
    for row in rows:
        score = row["lexical"]
        if vectors:
            similarity = cosine(vectors[args.query], vectors[row["excerpt"]])
            if not score and similarity < 0.5:
                continue
            score = 0.4 * score + 0.6 * max(0, similarity)
        if score:
            age = row["age_days"]
            decay = 0.9 if age is None or age < 0 else 0.5 + 0.5 * 2 ** (-age / 365)
            row["score"] = round(score * decay, 6)
            ranked.append(row)
    selected, seen, context, duplicates = [], set(), "", 0
    for row in sorted(ranked, key=lambda r: -r["score"]):
        text = row["excerpt"]
        if text.casefold() in seen or (vectors and any(
                cosine(vectors[text], vectors[r["excerpt"]]) > 0.98 for r in selected)):
            duplicates += 1
            continue
        prefix = f"[{row['source']}:{row['line']}] "
        if units(context + prefix + text + "\n") > args.budget:
            if selected:
                continue
            room = args.budget * 3 - len(prefix.encode()) - 4
            if room <= 0:
                continue
            text = text.encode()[:room].decode("utf-8", errors="ignore") + "…"
        context += prefix + text + "\n"
        seen.add(row["excerpt"].casefold())
        selected.append(row)
        if units(context) >= args.budget:
            break
    if clipped and vectors:
        warnings.append("semantic retrieval limited to the first 1024 lexical candidates")
    return dict(mode="hybrid" if vectors else "lexical", cache_hits=hits,
                budget=args.budget, estimated_tokens=units(context), context=context,
                matches=[{k: v for k, v in row.items() if k != "excerpt"} for row in selected],
                duplicates_removed=duplicates, warnings=warnings)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--query", required=True)
    parser.add_argument("--source", type=Path, action="append", default=[])
    parser.add_argument("--wiki", type=Path)
    parser.add_argument("--budget", type=int, default=1200)
    parser.add_argument("--ollama", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    try:
        report = retrieve(args)
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    if args.json:
        print(json.dumps(report, ensure_ascii=False))
    else:
        for warning in report["warnings"]:
            print(warning, file=sys.stderr)
        print(report["context"], end="")


if __name__ == "__main__":
    main()
