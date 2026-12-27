<p align="center">
  <img src="assets/banner.jpg" alt="adlc-loop — 6-Stage ADLC Orchestrator powered by adlc-gate Rust Core" width="100%" />
</p>

# adlc-loop

> Lightweight, full-loop **ADLC / ASDLC orchestrator skill** powered by **`adlc-gate`** — a zero-dependency Rust core CLI that enforces deterministic gates and wraps local agent tools.

![Version](https://img.shields.io/badge/version-0.7.0-2ea44f)
![Rust](https://img.shields.io/badge/Rust-stdlib--only-000000?logo=rust)
![Dependencies](https://img.shields.io/badge/crates-0-2ea44f)
![Exit Codes](https://img.shields.io/badge/exit%20codes-0%20%7C%201%20%7C%202-0969da)

## Why `adlc-loop`?

Instead of duplicating existing skills or relying on prompt-only reminders, `adlc-loop` keeps `SKILL.md` lean and routes **every deterministic check and local tool call** through one fast, offline-buildable Rust binary (`adlc-gate`).

```text
Agent (agy / claude / opencode / codex / gemini)
  └── reads skill/adlc-loop/SKILL.md (+ references/)
        └── calls `adlc-gate <subcommand> [--json]`
              ├── Core gates    → run, spec-check, diff-check, research-check, eval, risk
              ├── Code graph    → blast-radius (pure Rust), context (.adlc/code-graph.json)
              ├── Research/Wiki → research, panel, lessons, memory, benchmark, metrics
              ├── Execution     → dispatch, orchestrate, optimize, state, trace, hook
              ├── Operations    → monitor, observe, dashboard (.adlc/console/index.html)
              ├── UX/UI         → ui-journey (pure Rust inspect / validate / build)
              └── Checks        → security (optional `cs scan --diff`), doctor
```

## The 6-Stage Loop

| Stage | Focus | Gate / Tooling | Checkpoint |
| :--- | :--- | :--- | :--- |
| **1. Context & Spec** | Research open questions, map blast radius, write `SPEC.md` + `CONSTRAINTS.md` | `adlc-gate blast-radius`, `adlc-gate spec-check` | Stop & confirm spec |
| **2. Plan & Slice** | Thin, verifiable slices in `PLAN.md` | `planning-and-task-breakdown` | Ask if scope exceeds spec |
| **3. Build** | Incremental + TDD on isolated branch/worktree | `incremental-implementation`, `test-driven-development` | Small, focused commits |
| **4. 3-Tier Verify** | Deterministic + **UX/UI journey review (frontend)** + security | `adlc-gate run`, bundled `ui-journey-review`, `adlc-gate security` | No faked/skipped gates |
| **5. Review & Approval** | Fresh-context diff review vs `SPEC.md` + blast radius | `code-review-and-quality` | **Stop & ask human before merge** |
| **6. Feedback Loop** | Record durable decisions & tighten drifted gates | `llm-wiki`, `wiki.py index && lint` | Ask before global sync |

### Research before committing to a design

Use the [research guide](skill/adlc-loop/references/research.md) inside Stage 1. For example, ask
"Investigate whether two concurrent requests can create duplicate orders. Stop after the evidence and proposed test."
For a full build, carry each decision through the spec, plan and verification. These are agent instructions.
The Rust CLI checks spec structure and runs project checks. It does not assess source quality.

### Try the full loop locally

Build from this checkout. The example measures two dispatch outcomes with Python 3 and compares them to reviewed expectations. The CLI itself has no external dependencies.

```sh
cargo build --offline
gate=target/debug/adlc-gate
export ADLC_AGENT=demo
"$gate" dispatch --research deep --json
"$gate" research-check --spec examples/research/SPEC.md --research examples/research/RESEARCH.tsv
mkdir -p .adlc
"$gate" run --spec examples/research/SPEC.md --research examples/research/RESEARCH.tsv \
  --cmd 'python3 examples/research/observe.py target/debug/adlc-gate > .adlc/demo.tsv' \
  --actual .adlc/demo.tsv --json
"$gate" metrics --json
```

Use `lessons --query "write races"` for prior work in ~/wiki/wiki, or pass `--wiki DIR` for another compiled wiki. Review the [file formats and feedback process](skill/adlc-loop/references/research.md#verification-contract) before applying this to a feature. Existing projects can keep using plain `run`.

### Research, evaluation and feedback

The Rust binary embeds optional Python helpers. They need Python 3.9+ and its standard library. Existing Rust checks remain standalone. Keep .adlc private, including dashboard snapshots, cached sources, and model output.

```sh
mkdir -p .adlc
adlc-gate research --question "How is research routed?" --source examples/research/SPEC.md --source examples/research/RESEARCH.tsv --offline --json > .adlc/report.json
adlc-gate lessons --query "research" --json > .adlc/lessons.json
adlc-gate dashboard
```

Use the [source guide](skill/adlc-loop/references/engine.md) for public HTTPS, search, wiki audits and optional parallel Ollama reviews. The [benchmark guide](skill/adlc-loop/references/benchmark.md) covers paired behavioral checks, the judge protocol and interpreting regressions. The offline console reads the latest comparison, metrics, research history and wiki matches. For the current evaluation snapshot use RESEARCH.tsv and .adlc/actual.tsv in the project root.

### Project workflow in 0.6

Start with `adlc-gate memory --query "retry" --budget 800` to retrieve [cited excerpts](skill/adlc-loop/references/memory.md) offline. The default workflow needs no model server. Search and context estimates do not measure billed tokens.

- [Plan and coordinate changes](skill/adlc-loop/references/orchestrate.md) in isolated Git worktrees. Review patches before integration.
- [Compare revisions](skill/adlc-loop/references/optimize.md) using golden cases and a holdout, then apply or roll back a local Markdown revision.
- [Track usage and feedback](skill/adlc-loop/references/observe.md) from sanitized JSON Lines exports. Run `adlc-gate dashboard` for the current project plan, usage and unresolved issues.

### Usage, monitoring and comparison in 0.7

- Capture current-thread token counters with `adlc-gate observe --codex-current`. For automatic refresh set `ADLC_CAPTURE_USAGE=codex` before running stateful gates. See [pricing and privacy](skill/adlc-loop/references/observe.md).
- Read a sanitized health export with `adlc-gate monitor --source checks.jsonl`. Import the resulting transitions as described in [monitoring](skill/adlc-loop/references/monitor.md).
- Compare products or architecture options with a common set of [evidence-backed criteria](skill/adlc-loop/references/engine.md). Missing or conflicting structured evidence blocks a comparison.

## Install

### Option A: One-line script (macOS / Linux)

Installs `adlc-gate` to `~/.local/bin` (from GitHub Releases when available, or builds from source if `cargo` is installed), copies `skill/adlc-loop/` to `~/.config/skillshare/skills/adlc-loop`, and installs the bundled `skill/ui-journey-review/` alongside it (use `--skip-ui-journey` to skip):

```sh
curl -fsSL https://raw.githubusercontent.com/KPV2004/adlc-loop/main/install.sh | sh
```

Custom paths (e.g., if you don't use `skillshare`):

```sh
curl -fsSL https://raw.githubusercontent.com/KPV2004/adlc-loop/main/install.sh | sh -s -- \
  --bin-dir ~/.local/bin \
  --skill-dir ~/.agents/skills/adlc-loop
```

### Option B: Cargo (requires Rust)

```sh
cargo install --git https://github.com/KPV2004/adlc-loop.git
```

Then copy `skill/adlc-loop/` into your agent's skill directory and verify:

```sh
adlc-gate doctor
```

### Option C: From a local clone

```sh
git clone https://github.com/KPV2004/adlc-loop.git
cd adlc-loop
./install.sh --from-source
```

## Build & Test

```sh
cargo test
cargo build --release
```

### Releasing Prebuilt Binaries

Push a version tag (matching `Cargo.toml`) to trigger GitHub Actions (`release.yml`), which builds `aarch64-apple-darwin`, `x86_64-apple-darwin`, and `x86_64-unknown-linux-gnu` archives with SHA-256 checksums:

```sh
git tag v0.7.0 && git push origin v0.7.0
```

## Self-Improving Loop (Harness-level RSI)

`adlc-gate` turns `adlc-loop` into a lightweight, self-improving harness without extra dependencies:

- **Retry Budget & Circuit Breaker:** `adlc-gate run` tracks retries in `.adlc/state.json` (max **3 retries** per slice). If the same `error_sig` repeats **2 consecutive times**, `circuit_breaker` trips — stop patching and revisit `SPEC.md` or `PLAN.md`. A passing run resets the counter automatically.
- **Trace Ledger (`.adlc/traces.jsonl`):** Every failed gate or `hook post-tool` event is appended with `{ at, cmd, exit_code, error_sig, slice }`. Inspect recurring signatures in Stage 6 with `adlc-gate trace --tail 20`.
- **Risk-Based Human Gates:** `adlc-gate risk` flags edits touching sensitive paths (`CONSTRAINTS.md`, `.env`, `auth`, `schema`, `migration`, `payment`, `billing`, `security`) or core hubs (`backlinks >= 3`) as **`high`** risk requiring explicit human approval.
- **Lifecycle Hooks:** See [`skill/adlc-loop/references/hooks-guide.md`](skill/adlc-loop/references/hooks-guide.md) to wire [`hooks-agy.json`](skill/adlc-loop/references/hooks-agy.json) (Antigravity `agy`) or [`hooks-claude.json`](skill/adlc-loop/references/hooks-claude.json) (Claude Code) into your agent config (`hooks-example.json` kept for backwards compatibility):
  - `session-start` — concise resume card from `.adlc/state.json` (survives `/compact` and switching between `agy` / `claude` / `opencode`)
  - `pre-tool` — blocks suppressions, skipped/focused tests, secrets (`sk-`, `ghp_`, `gho_`, `AKIA`, private keys), and sensitive edits without `SPEC.md` (exit `2`)
  - `post-tool` — appends failures to `.adlc/traces.jsonl` and updates the circuit breaker
  - `stop` — warns once if uncommitted `git diff` exists without a passing `adlc-gate run`

## `adlc-gate` CLI Reference

| Command | Flags | Description |
| :--- | :--- | :--- |
| `adlc-gate run` | `[--research PATH --actual PATH]` `--spec PATH` `--base REF` `--cmd CMD` `--skip-diff` `--no-state` `--json` | Run `spec-check`, `diff-check`, optional verify command, and evidence comparison |
| `adlc-gate spec-check` | `--spec PATH` `--json` | Validate `SPEC.md` exists, is non-empty, and has required headings |
| `adlc-gate diff-check` | `--base REF` `--json` | Scan newly added `git diff` lines for suppressions & skipped/focused tests |
| `adlc-gate research-check` | `[--research PATH]` `[--spec PATH]` `--json` | Validate `RESEARCH.tsv` evidence contract against `SPEC.md` |
| `adlc-gate eval` | `--actual PATH` `[--research PATH]` `[--spec PATH]` `--json` | Compare actual outcomes against reviewed research expectations |
| `adlc-gate research` | `--question TEXT` `[--compare MATRIX.json]` `--source ...` `[--offline]` `[--audit-wiki DIR]` `--json` | Collect/verify source-backed research or run wiki audit (Python helper) |
| `adlc-gate panel` | `--model LOCAL_MODEL` `[--port N]` `[--judge]` `--json` | Local Ollama review/judge panel reading `report.json` on stdin |
| `adlc-gate benchmark` | `--cases FILE` `--before CMD` `--after CMD` `[--judge CMD]` `--json` | Paired behavioral benchmark comparing before/after commands |
| `adlc-gate memory` | `--query TEXT` `[--budget N]` `[--ollama]` `--json` | Retrieve cited project excerpts offline within a context budget |
| `adlc-gate lessons` | `--query TERM` `[--wiki DIR]` `--json` | Search compiled `~/wiki/wiki` for prior decisions and gotchas |
| `adlc-gate metrics` | `--json` | Print recorded verification and evaluation metrics |
| `adlc-gate orchestrate` | `[status\|run]` `[--plan PATH]` `[--worker PATH]` `[--jobs N]` `--json` | Coordinate isolated Git worktree task waves |
| `adlc-gate optimize` | `<compare\|apply\|rollback>` `[options]` | Compare revisions on golden cases + holdout, apply or roll back |
| `adlc-gate monitor` | `--source EVENTS.jsonl` `[--threshold N]` `[--recover N]` `[--watch N]` `--json` | Process sanitized production health checks into incidents/resolutions |
| `adlc-gate observe` | `[--import EVENTS.jsonl\|--codex-current\|--agent-stdin]` `[--prices PRICES.json]` `--json` | Track sanitized token usage, cost, latency, and incident history |
| `adlc-gate blast-radius` | `--repo PATH` `--limit N` `--json` | Built-in pure-Rust code graph indexer (TS/JS/RS/PY/GO, no Python needed) |
| `adlc-gate context` | `--repo PATH` `--file REL` `--depth N` `--cache PATH` `--refresh` `--json` | Cache code graph once and return BFS `read_list` subgraph for subagents |
| `adlc-gate ui-journey` | `inspect` \| `validate` \| `build` `[--output DIR]` `[--runtime-dir DIR]` `[--json]` | Pure-Rust PNG/JPEG/WebP inspect, SHA-256 checksum & `schemaVersion 2` validator, static exporter |
| `adlc-gate risk` | `--base REF` `--cache PATH` `--json` | Classify diff as `low` or `high` risk (sensitive paths / core hub `backlinks >= 3`) |
| `adlc-gate dispatch` | `--research local\|focused\|deep` \| `--files N --slices N --ui --risk low\|high` `--json` | Decide research depth or `inline` vs subagent roles (`researcher`/`implementer`/`ui-verifier`/`reviewer`) |
| `adlc-gate state` | `[show\|set]` `--stage N` `--slice ID` `--retries N` `--reset-retries` `--status S` `--json` | Read/update `.adlc/state.json` (stage, retries, circuit breaker) |
| `adlc-gate trace` | `--file PATH` `--tail N` `--json` | Inspect `.adlc/traces.jsonl` & recurring `error_sig` counts for Stage 6 RSI |
| `adlc-gate dashboard` | `--output DIR` `--state PATH` `--trace PATH` `--cache PATH` `--json` | Generate zero-network static HTML ADLC Console |
| `adlc-gate hook` | `pre-tool` \| `post-tool` \| `session-start` \| `stop` | Guard secrets/suppressions, log traces, resume state, warn on unverified stop |
| `adlc-gate security` | `--base REF` `--json` | Run `cs scan --diff <base>` if installed, else report `status: "skipped"` |
| `adlc-gate doctor` | `--json` | Check availability of local ADLC tools |

### Exit Codes

| Code | Meaning |
| :--- | :--- |
| `0` | Pass (or explicitly skipped optional tool) |
| `1` | Gate failure |
| `2` | Usage or environment error |

### Rules Enforced by `diff-check`

Scans **added lines only** (with left word-boundary checks for `fit(`, `xit(`, `fdescribe(`, `xdescribe(` so words like `profit(` do not false-positive):

- **Suppressions:** `@ts-ignore`, `@ts-nocheck`, `eslint-disable`, `biome-ignore`, `# noqa`
- **Disabled / focused tests:** `.skip(`, `.only(`, `xit(`, `xdescribe(`, `fit(`, `fdescribe(`, `@pytest.mark.skip`, `unittest.skip`

## Repository Layout

```text
.
├── Cargo.toml                         # Zero-dependency Rust crate (`adlc-gate` v0.7.0)
├── install.sh                         # One-line macOS/Linux installer
├── examples/research/                 # Runnable research/eval example
├── src/
│   ├── main.rs                        # CLI dispatch & exit codes
│   ├── checks.rs                      # spec-check, diff-check, verify --cmd
│   ├── indexer.rs                     # Pure-Rust code graph indexer
│   ├── graph.rs                       # Shared stdlib JSON parser & BFS subgraph cache
│   ├── ui_journey.rs                  # Pure-Rust ui-journey inspect / validate / build
│   ├── sha256.rs                      # Pure-Rust FIPS 180-4 SHA-256
│   ├── rsi.rs                         # state, trace, risk, dispatch & lifecycle hooks
│   ├── dashboard.rs                   # Zero-network static ADLC Console generator
│   ├── evidence.rs                    # Research/evaluation verification contract
│   ├── lessons.rs                     # Compiled wiki search
│   ├── metrics.rs                     # Recorded verification metrics
│   ├── tools.rs                       # doctor & security wrappers
│   └── json.rs                        # Minimal stdlib JSON formatter
├── tests/                             # Rust integration tests + Python helper unit tests
└── skill/
    ├── adlc-loop/
    │   ├── SKILL.md                   # Lean 6-stage orchestrator
    │   ├── references/                # Templates, checklists, hook configs & guides
    │   └── scripts/                   # Optional stdlib Python helpers (benchmark, memory, monitor, observe, optimize, orchestrate, panel, research)
    └── ui-journey-review/             # Bundled UX/UI flow canvas review skill
```

## Attribution

- `skill/ui-journey-review/` is bundled from [`OffloopHQ/ui-journey-review`](https://github.com/OffloopHQ/ui-journey-review) (commit `3e8b8a9`) so frontend tasks can run screenshot-based UX/UI journey reviews out of the box.
