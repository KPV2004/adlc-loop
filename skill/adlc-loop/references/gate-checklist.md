# ADLC Gate Checklist

Every tier reports an explicit status: `PASS`, `FAIL`, or `SKIP` (never silently omit a gate).

## 1. Deterministic Gate (`adlc-gate run`)
- [ ] `SPEC.md` exists, is non-empty, and includes headings: `Goal`, `Non-Goals`, `Acceptance Criteria`, `Blast Radius`, `Verify`, `Rollback`.
- [ ] `git diff` adds no new suppressions (`@ts-ignore`, `@ts-nocheck`, `eslint-disable`, `biome-ignore`, `# noqa`).
- [ ] `git diff` adds no disabled or focused tests (`.skip(`, `.only(`, `xit(`, `xdescribe(`, `fit(`, `fdescribe(`, `@pytest.mark.skip`, `unittest.skip`).
- [ ] Project `--cmd` (lint, typecheck, unit/integration tests) exits `0`.
- [ ] `adlc-gate run` overall exit code is `0`.

## 2. Visual / Manual UX/UI Gate (required for frontend / UI changes)
- [ ] Baseline (`before`) screenshots captured in Stage 1 before editing UI code.
- [ ] Real browser opened (Playwright MCP / Chrome DevTools MCP, or Obscura Live View `:9222`/`:9223`).
- [ ] For Thai/CJK text in Obscura: real `.ttf`/`.ttc` fonts copied into `~/.config/herdr-app/data/obscura/fonts/` (not symlinks).
- [ ] Matching `after` screenshots captured at the same viewport, theme, and fixture.
- [ ] Primary interactive flow exercised end-to-end; states checked (`default`, `hover`, `focus`, `loading`, `empty`, `error`).
- [ ] Keyboard navigation checked (`Tab`, `Shift+Tab`, `Enter`, `Esc`).
- [ ] Console errors and failed network requests checked.
- [ ] `ui-journey-review` canvas built via Rust core (`adlc-gate ui-journey inspect <review>/assets/*.png --json`, `validate <review>/journey.json`, `build <review>/journey.json --output <review>/site`; optional `layout.py` for shorthand spec JSON) and `REVIEW.md` records any missing light/dark theme honestly as a gap (never fabricated).
- [ ] Accessibility & typography checked: `prefers-contrast: more`, `prefers-reduced-motion`, contrast (4.5:1 body / 3:1 UI), and Thai/English glyph rendering.
- [ ] For AI Copilot / Generative UI: rendered output uses only allow-listed components from `SPEC.md` (schema validated, no raw HTML injection).

## 3. Security Gate (`adlc-gate security`)
- [ ] `adlc-gate security --base origin/main` run; report `PASS`, `FAIL`, or explicit `SKIP` (`cs` absent).
- [ ] For auth, untrusted input, storage, or external API changes: `security-and-hardening` checklist reviewed (no secrets committed, input validated, authz enforced).

## 4. Human Approval Gate (Stage 5)
- [ ] Fresh-context subagent review (`code-review-and-quality`) completed against `SPEC.md` and blast radius.
- [ ] Summary presented with gate exit codes, test results, visual evidence (if UI), security status, and open risks.
- [ ] Human explicitly approved merge / release / global skill sync.
