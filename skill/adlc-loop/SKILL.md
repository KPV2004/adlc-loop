---
name: adlc-loop
description: Lightweight 6-stage ADLC/ASDLC orchestrator that drives research, spec, plan, build, 3-tier verification gates (via the `adlc-gate` Rust core), review, and wiki feedback loop without duplicating existing skills.
---

# adlc-loop

Chain existing skills and local tools through 6 stages with **all deterministic checks and tool calls routed through `adlc-gate`** (the Rust core CLI). Do not duplicate the delegated skills.

## Pre-flight
Run `adlc-gate doctor` once per repo/session (`index-code` and `ui-journey` are built straight into `adlc-gate` in pure Rust; optional external tools: `markitdown`, `obscura`, `cs`, `wiki.py`).
Check `.adlc/state.json` via `adlc-gate hook session-start` to resume the active stage/slice after `/compact` or switching agents (`agy` ↔ `claude` ↔ `opencode`). Multi-agent lifecycle hooks setup: [hooks-guide.md](references/hooks-guide.md) ([hooks-agy.json](references/hooks-agy.json), [hooks-claude.json](references/hooks-claude.json)).

## Project tools
- Retrieve a bounded context with `adlc-gate memory --query "<topic>" --budget 800` using offline keyword search. Read the [context guide](references/memory.md).
- For parallel slices follow [task orchestration](references/orchestrate.md). Check dependencies, review the worker and patches, then integrate and test.
- For requested Codex usage tracking, use ADLC_CAPTURE_USAGE=codex on stateful runs in a private project workspace. Report the session scope and any unpriced usage. For approved health exports follow [monitoring](references/monitor.md). After releases use [usage and feedback](references/observe.md) to link incidents to checks. Review the dashboard before revising the plan.
- For recurring failures test [project-local revisions](references/optimize.md) against independent cases. Retain the baseline for rollback.

## 6-Stage Loop

### 1. Context, Research & Spec ("No Spec, No Build")
- Read `~/wiki/wiki/index.md` and `wiki/projects/<repo>.md` (if present).
- When a codebase exists, build/cache the code graph once: `adlc-gate context --repo <repo_root> --limit 180` (saves `.adlc/code-graph.json` and prints top hubs). Use `--refresh` only after structural file/export changes.
- For raw docs or web pages: `~/.local/bin/markitdown <file> -o out.md` (do **not** use `2>&1` due to `onnxruntime` stderr warnings) or `~/.local/bin/obscura fetch --dump markdown`. Use Context7 MCP (`mcp.context7.com/mcp`) for version-specific library docs.
- Before drafting the spec, use the [research guide](references/research.md) when a product or technical uncertainty could change the approach. Choose local, focused or deep research by decision impact, independently of agent dispatch. Search prior work with `adlc-gate lessons --query "<topic>" --json` and verify hits against current project evidence. For research-only requests, return findings and proposed checks here.
- For source collection follow [the engine guide](references/engine.md). Save the JSON report privately. Use host researchers for deep work. Do not start a model server, run local inference or send project data to another provider unless the user explicitly requests it. Review conflicting evidence before making a recommendation.
- **If the task touches frontend / UI:** capture **baseline (`before`) screenshots** in the real app/browser *before* editing any UI code (same viewport/theme/locale you will verify in Stage 4).
- Delegate to `spec-driven-development` + `constraint-driven-development` to author `SPEC.md` (from [spec-template.md](references/spec-template.md)) and `CONSTRAINTS.md`.
- Validate: `adlc-gate spec-check --spec SPEC.md`. For focused or deep builds, record testable decisions in RESEARCH.tsv per the guide and run `adlc-gate research-check --json` before planning.
- **STOP & ASK** the user to confirm `SPEC.md` and `CONSTRAINTS.md` before writing production code.

### 2. Plan & Slice
- Delegate to `planning-and-task-breakdown` to write thin, verifiable slices in `PLAN.md` (from [plan-template.md](references/plan-template.md)).
- For each research-backed criterion, put its ID and a reproducible check in the matching plan row. Resolve blocking unknowns before building the affected slice.
- **STOP & ASK** if scope, risk, or blast radius exceeds the approved `SPEC.md`.

### 3. Build
- Work on an isolated branch or worktree when appropriate.
- Delegate to `incremental-implementation` + `test-driven-development` (failing test first, minimal fix second).
- Keep commits small and aligned to one slice.

### 4. 3-Tier Verify Gates
For research-backed builds add `--research RESEARCH.tsv --actual .adlc/actual.tsv` to the Stage 4 run below. Generate fresh observations inside the project test command. Compare each research prediction to the actual result. If contradicted, reopen that question and investigate the mismatch. Preserve approved criteria and fix the implementation when the check is valid. Keep retry limits and approvals intact.
For behavioral changes compare the same cases on baseline and candidate per [benchmark.md](references/benchmark.md). Require deterministic checks even when an optional judge is used. Inspect regressions individually.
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
- Have the reviewer check that evidence applies to this version and that each linked test actually exercises the predicted failure. Report unverified claims explicitly.
- Summarize: gate exit codes, risk tier, test output, UX/UI evidence (`REVIEW.md` + before/after screenshots if frontend), security status (`pass`/`fail`/`skipped`), and remaining risks.
- Always obtain human confirmation before merging to main, pushing releases, or running global `skillshare` sync.

### 6. Feedback Loop (Outer RSI Loop)
- Run `adlc-gate metrics --json` with the same ADLC_AGENT label as verification. Cross-check recurrent failures against traces. Apply one supported improvement in the next local plan, then compare pass counts and duration over comparable runs. Discard ineffective changes.
- For durable research decisions, retain the source, applicable version, observed test result and when to revisit in the wiki. Keep speculative options out of established project facts.
- Inspect the local dashboard. Save `lessons --json` output to `.adlc/lessons.json` when reviewing prior work. Audit the wiki with `adlc-gate research --audit-wiki ~/wiki/wiki --json` before promoting a cross-project rule. Resolve conflicting claims from original sources.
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
For research run `adlc-gate dispatch --research <local|focused|deep> --json`. In deep mode launch the listed Product, Technical and Architecture researchers concurrently using the host agent tools. Give each the shared question and constraints. Follow the returned contract and synthesize once. When parallel agents are unavailable, cover the three perspectives inline and disclose this fallback.

For implementation and review run `adlc-gate dispatch [--slices N] [--ui] --json` to decide **inline vs subagent**:
- **`mode: "inline"`** (`<= 2` files, 1 slice, non-UI, low risk): do it directly in the main agent.
- **`mode: "subagents"`**: spawn only the listed roles (`researcher`, `implementer`, `ui-verifier`, `reviewer`).

Include the relevant evidence excerpt in the spec for implementers and reviewers. Share context by **artifact + graph subset**, never by re-reading the whole repo or forwarding long chat history:
- **Orchestrator (main):** owns the 6 stages, user checkpoints, and is the **single writer** to `~/wiki`.
- **Researcher (read-only):** reads `~/wiki/wiki/projects/<repo>.md` and uses the shared code graph. Returns focused findings per the research guide to the orchestrator without editing project files.
- **Implementer (isolated branch/worktree):** receives only `SPEC.md`, the active `PLAN.md` slice, and `adlc-gate context --file <target> --depth 1` (`read_list`).
- **Reviewer (fresh-context, read-only):** receives `git diff`, `SPEC.md`, the relevant plan row, linked test or manual procedure, observed results, and backlinks from `adlc-gate context --file <target>`.
- **UI Verifier (frontend / UI only):** opens the real browser, captures matching before/after screenshots, runs `ui-journey-review`, and returns `REVIEW.md` + journey canvas link.
- Subagents return any new gotchas/decisions as a short **Durable Findings** list; the Orchestrator files them into `~/wiki` in Stage 6.

## Hard Rules
- Never bypass `adlc-gate` exit codes or silence failures with suppressions/skipped tests.
- Never overwrite an existing global skill or run global `skillshare` sync without explicit user confirmation.
- **Stop-and-Ask format:** Whenever asking the user a decision or approval, present concise **multiple-choice options**, put the best option first prefixed with **`(Recommended)`**, and include an **`Other`** free-text option (use the host agent's interactive question tool such as `ask_question` when available, which provides `Other` automatically; otherwise list numbered options ending with `Other (type your answer)`).
