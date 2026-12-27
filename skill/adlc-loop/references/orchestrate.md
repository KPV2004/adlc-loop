# Task orchestration

Requires Python 3.9+ and a Git repository with a commit. Start in the repository root. Map reviewed plan slices to `.adlc/plan.json` and include the acceptance criteria and test instructions in each goal.

```json
{
  "tasks": [
    {"id":"S1","goal":"AC1 render the cart total and check rounding","files":["src/cart.tsx"]},
    {"id":"S2","goal":"AC2 describe supported currencies","files":["README.md"],"role":"writer"},
    {"id":"S3","goal":"AC1 and AC2 verify currency labels","files":["tests/cart.ts"],"depends_on":["S1","S2"]}
  ]
}
```

Use exact repository-relative paths. IDs use ASCII letters, digits, underscores and dashes, starting with a letter or digit. The default status is `pending`. A missing or `auto` role resolves from the file list in priority order (tests, frontend, documentation, backend, general implementation). Override it for mixed tasks. The worker receives this role and decides how to use it.

```sh
adlc-gate orchestrate status --json
adlc-gate orchestrate run --worker /absolute/path/to/trusted-worker --jobs 2 --timeout 900 --json
adlc-gate orchestrate status
```

Use `--plan PATH` for another plan. Status validates IDs, references and cycles, then reports tasks in dependency order with unmet prerequisites and integrated count. Only pending tasks with all prerequisites marked `done` are ready. Use `blocked` for a manual hold.

## Worker contract

Supply an explicitly trusted executable by path. The CLI invokes it directly without a shell and sends one resolved task object on stdin as UTF-8 JSON. Each worker runs in a disposable detached worktree at the same committed HEAD. Uncommitted files and ignored local configuration are absent. The executable should edit only declared files, run the relevant checks, wait for its own subprocesses and exit zero on success. Avoid credentials in output. Worktrees share Git metadata and host permissions. Use only trusted workers, plans and repositories. Keep branch management, network publishing and wiki writes outside workers.

## Review and advance

Each run processes one ready wave with up to 16 concurrent workers. The CLI saves logs and binary-capable patches under `.adlc/patches/<run>/`, removes the disposable trees and updates the plan. Empty output, unexpected changed files, timeout or worker failure yield `failed`. Ignored untracked files are excluded. Overlapping declared file scopes among successful workers yield `conflict` and retain both patches. Independent patches enter `review`. Distinct files can still have semantic conflicts.

Inspect the patch and its recorded base. Run `git apply --check <patch>` against your current checkout, then review and integrate through the project's normal approval and verification process. Nothing merges automatically. Mark a task `done` only once its changes are committed and present in HEAD. Reset a failed or rejected task to `pending` after correcting the cause. Run again to unlock the next wave.

Exit codes are 0 for successful inspection or collected patches, 1 for worker failures or conflicts and 2 for invalid input, missing prerequisites or no ready work. If interrupted, inspect `git worktree list` and the plan lock before recovering abandoned worktrees or removing a stale lock.
