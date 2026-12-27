# Plan: <Feature or Change Title>

Spec: `SPEC.md` (status: approved)

| Slice | Evidence / AC | Goal | Target files | Risk | Verify command | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :---: |
| S1 | R1 / AC1 | <thin verifiable change> | `<path/to/file>` | low / high | `adlc-gate run --spec SPEC.md --base HEAD --cmd "<cmd>"` | [ ] |
| S2 | AC2 | <next slice> | `<path/to/file>` | low / high | `<cmd>` | [ ] |

## Notes & Dependencies
- Run `adlc-gate context --file <target> --depth 1` before assigning an implementer slice.
- Stop and re-check `SPEC.md` if any slice expands outside the approved blast radius.
