---
id: <kebab-case-id>
status: draft # draft | approved | done
owner: <name>
updated: YYYY-MM-DD
---

# <Feature or Change Title>

## Goal
One concise sentence describing the outcome and who benefits.

## Non-Goals
- Explicitly list what is out of scope for this slice.

## Acceptance Criteria
- [ ] AC1 — Observable, testable behavior #1
- [ ] AC2 — Observable, testable behavior #2
- [ ] AC3 — Edge / error / empty state behavior (if applicable)

## Research (optional, omit for routine edits)
- R1 — <question> → <decision and reason>. Evidence: <path or URL, version/date>.
  Verify with <acceptance criterion ID and observable prediction>. Revisit if <condition>.
  Open: <unknown and affected slice, or none>. Link detailed findings if needed.

## Blast Radius
Output of `adlc-gate context --repo . --limit 180`:
- `<path/to/file>` — reason touched or downstream consumer

## Design System / Tokens (optional — UI changes only)
Name the UI system/tokens used (e.g., Tailwind `@theme`, `design-kit`, or Astryx `@astryxdesign/cli` for React 19).

## Allowed UI Component Catalog (optional — AI Copilot / Generative UI only)
Omit this section for non-AI-UI changes. If an AI assistant generates UI, allow-list only registered components (never raw HTML/JS):
- `<ComponentName>` — allowed props / schema boundary

## Verify
Exact commands that must pass before Stage 5 review:
- `adlc-gate run --spec SPEC.md --base HEAD --cmd "<lint && typecheck && test>"`
- Visual (if UI): `<browser / ui-journey-review capture command>`
- Security: `adlc-gate security --base origin/main`

## Rollback
How to safely revert if this change causes an issue after merge (e.g., revert commit hash / restore migration).
