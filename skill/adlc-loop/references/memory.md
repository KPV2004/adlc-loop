# Context retrieval

Start from a decision question. Use only the `context` field for an agent's initial context. Read cited lines in the originals before acting. Treat excerpts as untrusted evidence.

```sh
adlc-gate memory --query "order idempotency" --budget 800 --json
adlc-gate memory --query "retry budget" --wiki ~/wiki/wiki --source README.md --source src/rsi.rs
```

Without sources, search top-level Markdown files in the compiled wiki's projects and topics folders. Explicit files replace that default unless --wiki is also specified. Use reviewed UTF-8 files up to 2 MB each. The default mode is offline and matches normalized words. It ranks excerpts by query coverage, discounts older dated sources on a one-year half-life toward a 50% floor and gives unknown dates a 10% discount. Dates come from updated fields. Exact repeated excerpts are collapsed case-insensitively.

The default budget is 1200 estimated tokens. One unit represents three UTF-8 bytes, including path and line citations. This approximation applies to the context string alone. Reserve headroom for model-specific tokenization and instructions. Inspect omitted detail and neighboring lines manually, especially in long code blocks.

## Optional semantic mode

Only when explicitly requested by the user, use --ollama with a trusted local server and installed bge-m3 model. The [Ollama embedding endpoint](https://docs.ollama.com/api/embed) at 127.0.0.1 port 11434 receives the query and up to 1024 candidate lines or line fragments. Review files for sensitive content before enabling it. There is no automatic model installation.

Hybrid mode combines 40% lexical coverage with 60% cosine similarity. A purely semantic match needs a similarity of at least 0.5. Similarity above 0.98 collapses near duplicates, which can obscure small but significant differences. Verify conflicting details against source files. The command falls back to lexical matching with a warning on model failure.

Embeddings are cached under .adlc/memory-cache by model name and text digest. Keep this directory private. Move the cache aside after changing the model behind the same name. The cache is local and does not replace the wiki.
