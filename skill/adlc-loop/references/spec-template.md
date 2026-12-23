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
- [ ] Observable, testable behavior #1
- [ ] Observable, testable behavior #2
- [ ] Edge / error / empty state behavior (if applicable)

## Blast Radius
Output of `adlc-gate blast-radius --repo . --limit 180`:
- `<path/to/file>` — reason touched or downstream consumer

## Verify
Exact commands that must pass before Stage 5 review:
- `adlc-gate run --spec SPEC.md --base HEAD --cmd "<lint && typecheck && test>"`
- Visual (if UI): `<browser / ui-journey-review capture command>`
- Security: `adlc-gate security --base origin/main`

## Rollback
How to safely revert if this change causes an issue after merge (e.g., revert commit hash / restore migration).
