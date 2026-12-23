---
name: adlc-loop
description: Lightweight 6-stage ADLC/ASDLC orchestrator that drives spec, plan, build, 3-tier verification gates (via the `adlc-gate` Rust core), review, and wiki feedback loop without duplicating existing skills.
---

# adlc-loop

Chain existing skills and local tools through 6 stages with **all deterministic checks and tool calls routed through `adlc-gate`** (the Rust core CLI). Do not duplicate the delegated skills.

## Pre-flight
Run `adlc-gate doctor` once per repo/session to see available local tools (`git`, `python3`, `index-code.py`, `markitdown`, `obscura`, `cs`, `wiki.py`).

## 6-Stage Loop

### 1. Context & Spec ("No Spec, No Build")
- Read `~/wiki/wiki/index.md` and `wiki/projects/<repo>.md` (if present).
- Check blast radius: `adlc-gate blast-radius --repo <repo_root> --limit 180`.
- For raw docs or web pages: `~/.local/bin/markitdown <file> -o out.md` (do **not** use `2>&1` due to `onnxruntime` stderr warnings) or `~/.local/bin/obscura fetch --dump markdown`. Use Context7 MCP (`mcp.context7.com/mcp`) for version-specific library docs.
- Delegate to `spec-driven-development` + `constraint-driven-development` to author `SPEC.md` (from [spec-template.md](references/spec-template.md)) and `CONSTRAINTS.md`.
- Validate: `adlc-gate spec-check --spec SPEC.md`.
- **STOP & ASK** the user to confirm `SPEC.md` and `CONSTRAINTS.md` before writing production code.

### 2. Plan & Slice
- Delegate to `planning-and-task-breakdown` to write thin, verifiable slices in `PLAN.md`.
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
   Exit `0` = pass, `1` = fail (fix root cause; never add `@ts-ignore`, `eslint-disable`, `.skip(`, or `.only(`), `2` = environment error.
2. **Visual / Manual (UI changes only):**
   - Open a real agent browser: **Playwright MCP / Chrome DevTools MCP** for pixel-accurate CSS/auth/console checks, or **Obscura Live View** (`obscura serve --port 9222` + Herdr `mods/obscura-live` at `:9223`; copy real `.ttf`/`.ttc` fonts into `~/.config/herdr-app/data/obscura/fonts/` — symlinks are ignored).
   - Delegate to `ui-journey-review` for before/after screenshots, states (`default`, `hover`, `focus`, `loading`, `empty`, `error`), keyboard navigation, and `REVIEW.md`.
   - **STOP & REPORT** honestly if a required theme/state capture is unavailable; never fake or invert screenshots.
3. **Security (via `adlc-gate`):**
   - Run `adlc-gate security --base origin/main --json` (invokes `cs scan --diff origin/main` if `@openai/codex-security` is installed; otherwise returns explicit `status: "skipped"`).
   - For untrusted input, auth, storage, or external APIs, delegate to `security-and-hardening`.

### 5. Review & Human Approval
- Run a fresh-context subagent review using `code-review-and-quality` against `SPEC.md`, the diff, and the blast-radius list from Stage 1.
- Summarize: gate exit codes, test output, visual evidence (if UI), security status (`pass`/`fail`/`skipped`), and remaining risks.
- **STOP & ASK** the human before merging, pushing releases, or syncing shared skills globally.

### 6. Feedback Loop
- Delegate to `llm-wiki`: record durable decisions, gotchas, or hard-won fixes in `~/wiki`.
- If an agent drifted during the loop, tighten `SPEC.md`, `CONSTRAINTS.md`, or `adlc-gate` rules—do not only patch the output.
- Finish wiki updates with:
  ```sh
  python3 ~/wiki/scripts/wiki.py index && python3 ~/wiki/scripts/wiki.py lint
  ```
  then commit the wiki changes.

## Hard Rules
- Never bypass `adlc-gate` exit codes or silence failures with suppressions/skipped tests.
- Never overwrite an existing global skill or run global `skillshare` sync without explicit user confirmation.
- **Stop-and-Ask format:** Whenever asking the user a decision or approval, present concise **multiple-choice options**, put the best option first prefixed with **`(Recommended)`**, and include an **`Other`** free-text option (use the host agent's interactive question tool such as `ask_question` when available, which provides `Other` automatically; otherwise list numbered options ending with `Other (type your answer)`).
