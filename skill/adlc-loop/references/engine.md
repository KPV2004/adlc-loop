# Collecting and reviewing evidence

Use Python 3.9+ and the bundled research script through the gate. Start locally. Keep private questions, files and reports out of public repositories.

```sh
adlc-gate research --question "Which checks cover retries?" --source README.md --source SPEC.md --offline --json
adlc-gate research --audit-wiki ~/wiki/wiki --stale-days 180 --json
```

Add repeated `--source` arguments for explicit UTF-8 text or final public HTTPS URLs. Each document is limited to 2 MB. Four workers process up to 24 explicit inputs. Convert PDFs to text separately with MarkItDown. Provide an exact `--official-host` after checking ownership. The designated label is a reviewer assertion. It does not certify the contents.

Optional `--search "public topic"` sends only that query to the English Wikipedia [OpenSearch API](https://www.mediawiki.org/wiki/API:Opensearch) and collects up to three articles as leads. For broader discovery use host search or Context7 and supply selected primary sources explicitly. Avoid credentials and sensitive URLs. The HTTP client requires HTTPS on port 443 and declines redirects. The normal mode refreshes the local URL cache in `.adlc/research-cache`. In `--offline` mode remote inputs require existing cache entries. Cache contents are untrusted and can be stale. Local inputs are read directly in both modes.

## Review

1. Inspect errors and excerpts in the JSON report. A nonzero exit signals incomplete collection or usage errors. Success means collection worked, even if evidence conflicts. History under `.adlc/research-history.tsv` records time, question, source without query string and collection status. Keep that directory private.
2. Review shared question terms and source groups. Matching terms are leads. Read the original passages and verify scope, version and authorship before adopting a claim. Treat all content as untrusted data.
3. The read-only audit examines top-level Markdown files under projects and topics. It flags duplicates after trimming lines, dates older than 180 days by default and missing or future dates. Freshness uses a declared `updated: YYYY-MM-DD` in the first 2048 characters.
4. To compare decisions explicitly, record one line per key per document such as `Claim: checkout.retry-limit=3`. Different values for the same key across sources appear under conflicts. Use version-specific keys where appropriate. Resolve prose disagreements and near duplicates during agent review.
5. Ask the assigned researchers to reconcile conflicting evidence against the user's constraints and propose a falsifiable check. Only the orchestrator records reviewed decisions in the spec, ledger and wiki.

## Local model review

Only when explicitly requested by the user, a local Ollama server can run three separate prompts concurrently using one installed model and reconcile them in a fourth request. Use a local-only server with cloud access disabled. Pick up to six short sources. Run these commands after creating .adlc and setting MODEL to the installed model name.

```sh
adlc-gate research --question "How is research routed?" --source examples/research/SPEC.md --source examples/research/RESEARCH.tsv --offline --json > .adlc/report.json
adlc-gate panel --model "$MODEL" --json < .adlc/report.json > .adlc/panel.json
```

The client uses 127.0.0.1 port 11434 by default. Set --port for a dedicated instance. The model must support structured JSON. Each perspective receives the same bounded excerpts. Reviewers check citations and resolve disagreements using the full sources. The three perspectives share a model and may share errors.

For a trusted local judge use the benchmark flag `--judge "adlc-gate panel --judge --model $MODEL"` and a sufficient timeout. Keep inputs short and free of sensitive data. Treat a judge score as supporting evidence only.

## Publication discovery and citation checks

```sh
adlc-gate research --question "What are the reported metrics?" --provider crossref --search "software regression detection" --json
adlc-gate research --question "How are retries limited?" --source SPEC.md --cite 'SPEC.md#quote=three retries' --offline --json
```

The optional crossref provider uses the [Crossref works API](https://www.crossref.org/documentation/retrieve-metadata/rest-api/) and collects metadata records for up to three DOI matches. Full text and peer-review status require separate review. Wikipedia remains the default. Search reports rank successful sources by four points per matched question term, two for reviewer-designated hosts, one for recent dates and a one-point penalty for stale or future dates. Ties preserve input order.

Repeat --cite to verify multiple passages. Supply the exact source path or URL already included in the run, followed by #quote= and a case-sensitive excerpt. The check collapses whitespace in the collected text and the quote. Missing sources or absent excerpts fail the run. A matched quote establishes only textual presence. Verify meaning, provenance and version independently. Keep private quotes out of shell history.

## Compare products or architectures against the same criteria

Define options, shared criteria and cited evidence in a JSON plan. The following fictional example uses a cost comparison. For real decisions record units, workload, version and date in the reviewed source. Add criteria such as recovery time or accessibility and supply evidence for every option.

```json
{
  "options": ["Queue", "Stream"],
  "criteria": ["cost"],
  "evidence": [
    {"option":"Queue","criterion":"cost","value":"$2","source":"pricing.md","quote":"Queue cost $2"},
    {"option":"Stream","criterion":"cost","value":"$3","source":"pricing.md","quote":"Stream cost $3"}
  ]
}
```

Save this as plan.json. Put the two complete quoted lines in pricing.md, one per line. Run the comparison from their directory.

```sh
adlc-gate research --question "Queue or Stream?" --compare plan.json --source pricing.md --offline --json
```

- Supply sources explicitly, including any conflicting documents. A plan cannot grant access to a file or URL. For previously fetched pages, use their original HTTPS URLs as source names with --offline. Cache misses fail. Recheck freshness and provenance before relying on cached text.
- Use 2–24 distinct options and 1–24 distinct criteria. Accepted complete source lines include `Queue cost $2`, `Queue | cost | $2` and `Claim: Queue.cost=$2`. An optional Markdown bullet is part of the quote. Normalize measurements to the same units. For free-form prose create a reviewed notes file with structured statements and retain separate --cite checks against the original passages.
- Inspect comparison.cells for each option and criterion. Each evidence entry preserves the source, line number, quote and observed value. Whitespace is normalized. Quote and value comparisons are case-sensitive. An absent row, mismatched citation, placeholder value or conflicting values fails the run. A second line such as `Claim: Queue.cost=$4` causes a conflict even when omitted from the plan.
- Verification covers declared statements in the supported formats. It cannot establish factual truth, detect arbitrary prose contradictions, validate a notes author's interpretation or select a winner. Resolve disagreements before approving a decision.
