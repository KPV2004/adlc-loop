---
name: adlc-loop
description: Lightweight 6-stage ADLC/ASDLC orchestrator that drives spec, plan, build, 3-tier verification gates (via the `adlc-gate` Rust core), review, and wiki feedback loop without duplicating existing skills.
---

# adlc-loop

Chain existing skills and local tools through 6 stages with **all deterministic checks and tool calls routed through `adlc-gate`** (the Rust core CLI). Do not duplicate the delegated skills.

## Pre-flight
Run `adlc-gate doctor` once per repo/session (`index-code` and `ui-journey` are built straight into `adlc-gate` in pure Rust; optional external tools: `markitdown`, `obscura`, `cs`, `wiki.py`).
Check `.adlc/state.json` via `adlc-gate hook session-start` to resume the active stage/slice after `/compact` or switching agents (`agy` ↔ `claude` ↔ `opencode`). Multi-agent lifecycle hooks setup: [hooks-guide.md](references/hooks-guide.md) ([hooks-agy.json](references/hooks-agy.json), [hooks-claude.json](references/hooks-claude.json)).

## 6-Stage Loop

### 1. Context & Spec ("No Spec, No Build")
- Read `~/wiki/wiki/index.md` and `wiki/projects/<repo>.md` (if present).
- Build/cache the code graph once: `adlc-gate context --repo <repo_root> --limit 180` (saves `.adlc/code-graph.json` and prints top hubs). Use `--refresh` only after structural file/export changes.
- For raw docs or web pages: `~/.local/bin/markitdown <file> -o out.md` (do **not** use `2>&1` due to `onnxruntime` stderr warnings) or `~/.local/bin/obscura fetch --dump markdown`. Use Context7 MCP (`mcp.context7.com/mcp`) for version-specific library docs.
- **If the task touches frontend / UI:** capture **baseline (`before`) screenshots** in the real app/browser *before* editing any UI code (same viewport/theme/locale you will verify in Stage 4).
- Delegate to `spec-driven-development` + `constraint-driven-development` to author `SPEC.md` (from [spec-template.md](references/spec-template.md)) and `CONSTRAINTS.md`.
- Validate: `adlc-gate spec-check --spec SPEC.md`.
- **STOP & ASK** the user to confirm `SPEC.md` and `CONSTRAINTS.md` before writing production code.

### 2. Plan & Slice
- Delegate to `planning-and-task-breakdown` to write thin, verifiable slices in `PLAN.md` (from [plan-template.md](references/plan-template.md)).
- **STOP & ASK** if scope, risk, or blast radius exceeds the approved `SPEC.md`.

### 3. Build
- Work on an isolated branch or worktree when appropriate.
- Delegate to `incremental-implementation` + `test-driven-development` (failing test first, minimal fix second).
- Keep commits small and aligned to one slice.

### 4. 3-Tier Verify Gates
Follow [gate-checklist.md](references/gate-checklist.md):
1. **Deterministic (via `adlc-gate`):**
   ```sh
   adlc-gate run --spec SPEC.md --base HEAD --cmd "<lint && typecheck && test cmd>" --json
   ```
   Exit `0` = pass (resets retry counter), `1` = fail (fix root cause; never add `@ts-ignore`, `eslint-disable`, `.skip(`, or `.only(`), `2` = environment error.
   - **Retry Budget & Circuit Breaker (enforced in `.adlc/state.json`):** max **3 retries** per slice; if the **same `error_sig` repeats 2 consecutive times**, `circuit_breaker` trips — **STOP** patching and escalate or revisit `SPEC.md` / `PLAN.md`.
   - Every failure is automatically appended to `.adlc/traces.jsonl` (`at`, `cmd`, `exit_code`, `error_sig`, `slice`).
2. **Visual / Manual UX/UI Review (required for frontend / UI changes):**
   - Open a real agent browser: **Playwright MCP / Chrome DevTools MCP** for pixel-accurate CSS/auth/console checks, or **Obscura Live View** (`obscura serve --port 9222` + Herdr `mods/obscura-live` at `:9223`; copy real `.ttf`/`.ttc` fonts into `~/.config/herdr-app/data/obscura/fonts/` — symlinks are ignored).
   - Delegate to the bundled **`ui-journey-review`** skill (`../ui-journey-review` or `~/.config/skillshare/skills/ui-journey-review`): capture `after` screenshots matching the Stage 1 baseline, exercise interactive flows and states (`default`, `hover`, `focus`, `loading`, `empty`, `error`), check keyboard navigation (`Tab`, `Shift+Tab`, `Enter`, `Esc`), and validate/build the navigable review canvas + `REVIEW.md` via the **Rust core (`adlc-gate`)**:
     ```sh
     adlc-gate ui-journey inspect <review>/assets/*.png --json
     adlc-gate ui-journey validate <review>/journey.json
     adlc-gate ui-journey build <review>/journey.json --output <review>/site
     ```
     *(If authoring a shorthand spec JSON without coordinates, optional `layout.py` is still available in `ui-journey-review/scripts/`.)*
   - **STOP & REPORT** honestly if a required light/dark theme or state capture is unavailable; never fake or invert screenshots.
3. **Security (via `adlc-gate`):**
   - Run `adlc-gate security --base origin/main --json` (invokes `cs scan --diff origin/main` if `@openai/codex-security` is installed; otherwise returns explicit `status: "skipped"`).
   - For untrusted input, auth, storage, or external APIs, delegate to `security-and-hardening`.

### 5. Review & Human Approval
Check risk tier via `adlc-gate risk --base HEAD --json` and apply this checkpoint matrix consistently:

| Risk tier | Criteria | Stage 1 & 2 | Stage 5 (merge/release/global sync) |
| :--- | :--- | :--- | :--- |
| **Low risk** | Docs, tests, isolated edits, `backlinks <= 2` | Brief summary OK (pause only if ambiguous) | Streamlined approval after all gates + reviewer pass |
| **High risk** | `auth`, `schema`, `migration`, `payment`, `billing`, `security`, `.env`, or hub with `backlinks >= 3` | **Mandatory STOP & ASK** before building | **Mandatory STOP & ASK** with full evidence |

- Run a fresh-context subagent review using `code-review-and-quality` against `SPEC.md`, the diff, and the blast-radius list from Stage 1.
- Summarize: gate exit codes, risk tier, test output, UX/UI evidence (`REVIEW.md` + before/after screenshots if frontend), security status (`pass`/`fail`/`skipped`), and remaining risks.
- Always obtain human confirmation before merging to main, pushing releases, or running global `skillshare` sync.

### 6. Feedback Loop (Outer RSI Loop)
- Inspect recurring failures via `adlc-gate trace --tail 20` and delegate to `llm-wiki`: record durable decisions, gotchas, or hard-won fixes in `~/wiki`.
- **Repo rule vs global skill rule:** fix project-specific drift in the repo's `CONSTRAINTS.md` / `SPEC.md`; promote a rule into `adlc-loop` or `adlc-gate` only when the same pattern repeats across **≥ 2 repos** (prevents skill bloat/overfitting).
- **Trace hygiene:** when `.adlc/traces.jsonl` grows large, archive old lines (e.g. `.adlc/traces-YYYY-MM.jsonl`) after distilling durable lessons.
- **Anti-overfitting rule:** whenever adding a new gate rule from a trace, verify it against golden fixtures across multiple repos (`cargo test`) before syncing the updated skill globally.
- Finish wiki updates with:
  ```sh
  python3 ~/wiki/scripts/wiki.py index && python3 ~/wiki/scripts/wiki.py lint
  ```
  then commit the wiki changes.

## Subagent & Shared Graph Protocol
Before delegating, run `adlc-gate dispatch [--slices N] [--ui] --json` to decide **inline vs subagent**:
- **`mode: "inline"`** (`<= 2` files, 1 slice, non-UI, low risk): do it directly in the main agent.
- **`mode: "subagents"`**: spawn only the listed roles (`researcher`, `implementer`, `ui-verifier`, `reviewer`).

Share context by **artifact + graph subset**, never by re-reading the whole repo or forwarding long chat history:
- **Orchestrator (main):** owns the 6 stages, user checkpoints, and is the **single writer** to `~/wiki`.
- **Researcher (read-only):** reads `~/wiki/wiki/projects/<repo>.md` and builds `.adlc/code-graph.json` once via `adlc-gate context`.
- **Implementer (isolated branch/worktree):** receives only `SPEC.md`, the active `PLAN.md` slice, and `adlc-gate context --file <target> --depth 1` (`read_list`).
- **Reviewer (fresh-context, read-only):** receives only `git diff`, `SPEC.md`, and backlinks from `adlc-gate context --file <target>`.
- **UI Verifier (frontend / UI only):** opens the real browser, captures matching before/after screenshots, runs `ui-journey-review`, and returns `REVIEW.md` + journey canvas link.
- Subagents return any new gotchas/decisions as a short **Durable Findings** list; the Orchestrator files them into `~/wiki` in Stage 6.

## Hard Rules
- Never bypass `adlc-gate` exit codes or silence failures with suppressions/skipped tests.
- Never overwrite an existing global skill or run global `skillshare` sync without explicit user confirmation.
- **Stop-and-Ask format:** Whenever asking the user a decision or approval, present concise **multiple-choice options**, put the best option first prefixed with **`(Recommended)`**, and include an **`Other`** free-text option (use the host agent's interactive question tool such as `ask_question` when available, which provides `Other` automatically; otherwise list numbered options ending with `Other (type your answer)`).
