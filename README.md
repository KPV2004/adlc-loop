# adlc-loop

> Lightweight, full-loop **ADLC / ASDLC orchestrator skill** powered by **`adlc-gate`** — a zero-dependency Rust core CLI that enforces deterministic gates and wraps local agent tools.

![Rust](https://img.shields.io/badge/Rust-stdlib--only-000000?logo=rust)
![Dependencies](https://img.shields.io/badge/crates-0-2ea44f)
![Exit Codes](https://img.shields.io/badge/exit%20codes-0%20%7C%201%20%7C%202-0969da)

## Why `adlc-loop`?

Instead of duplicating existing skills or relying on prompt-only reminders, `adlc-loop` keeps `SKILL.md` lean and routes **every deterministic check and local tool call** through one fast, offline-buildable Rust binary (`adlc-gate`).

```text
Agent (agy / claude / opencode / gemini)
  └── reads skill/adlc-loop/SKILL.md (+ references/)
        └── calls `adlc-gate <subcommand> [--json]`
              ├── spec-check    → SPEC.md presence & required sections
              ├── diff-check    → git diff hygiene (suppressions, .skip, .only)
              ├── run           → spec-check + diff-check + optional --cmd
              ├── blast-radius  → wraps index-code.py code graph
              ├── security      → optional `cs scan --diff` (explicit SKIP if absent)
              └── doctor        → local tool availability report
```

## The 6-Stage Loop

| Stage | Focus | Gate / Tooling | Checkpoint |
| :--- | :--- | :--- | :--- |
| **1. Context & Spec** | Read wiki context, map blast radius, write `SPEC.md` + `CONSTRAINTS.md` | `adlc-gate blast-radius`, `adlc-gate spec-check` | Stop & confirm spec |
| **2. Plan & Slice** | Thin, verifiable slices in `PLAN.md` | `planning-and-task-breakdown` | Ask if scope exceeds spec |
| **3. Build** | Incremental + TDD on isolated branch/worktree | `incremental-implementation`, `test-driven-development` | Small, focused commits |
| **4. 3-Tier Verify** | Deterministic + visual/manual (UI) + security | `adlc-gate run`, `ui-journey-review`, `adlc-gate security` | No faked/skipped gates |
| **5. Review & Approval** | Fresh-context diff review vs `SPEC.md` + blast radius | `code-review-and-quality` | **Stop & ask human before merge** |
| **6. Feedback Loop** | Record durable decisions & tighten drifted gates | `llm-wiki`, `wiki.py index && lint` | Ask before global sync |

## Quick Start

### Build & Test

```sh
cargo test
cargo build --release
```

### Install Binary

```sh
cp target/release/adlc-gate ~/.local/bin/adlc-gate
adlc-gate doctor
```

### Install Skill

Copy `skill/adlc-loop/` into your skill directory (for example `~/.config/skillshare/skills/adlc-loop/`) and sync to your agents (`agy`, `claude`, `opencode`, `gemini`).

## `adlc-gate` CLI Reference

| Command | Flags | Description |
| :--- | :--- | :--- |
| `adlc-gate run` | `--spec PATH` `--base REF` `--cmd CMD` `--skip-diff` `--json` | Run `spec-check`, `diff-check`, and optional verify command |
| `adlc-gate spec-check` | `--spec PATH` `--json` | Validate `SPEC.md` exists, is non-empty, and has required headings |
| `adlc-gate diff-check` | `--base REF` `--json` | Scan newly added `git diff` lines for suppressions & skipped/focused tests |
| `adlc-gate blast-radius` | `--repo PATH` `--limit N` `--json` | Wrap `index-code.py` for code graph / blast radius |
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
├── Cargo.toml                         # Zero-dependency Rust crate (`adlc-gate`)
├── src/
│   ├── main.rs                        # CLI dispatch & exit codes
│   ├── checks.rs                      # spec-check, diff-check, verify --cmd
│   ├── tools.rs                       # doctor, blast-radius, security wrappers
│   └── json.rs                        # Minimal stdlib JSON formatter
├── tests/
│   └── gate_cli.rs                    # Integration tests using temp git repos
└── skill/
    └── adlc-loop/
        ├── SKILL.md                   # Lean 6-stage orchestrator
        └── references/
            ├── spec-template.md       # Machine-readable SPEC.md template
            └── gate-checklist.md      # 4-gate pass/fail checklist
```
