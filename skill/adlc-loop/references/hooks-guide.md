# Multi-agent hooks setup (`adlc-loop`)

`adlc-gate hook` parses payloads from **Claude Code** (`tool_input.file_path`, `content`, `new_string`, `command`)
and **Antigravity (`agy`)** (`tool_args`/`args`/`tool_input` with `Path`, `Content`, `Replacement`, `Edits[*].Replacement`,
`CommandLine`), plus generic direct flags.

| Agent | Hook config file | How to wire |
| :--- | :--- | :--- |
| **Antigravity (`agy`)** | [hooks-agy.json](hooks-agy.json) | Copy/merge the `"adlc-loop"` block into `.agents/hooks.json` (project) or `~/.gemini/config/hooks.json` (global; keep existing hooks like `herdr-agent-resume`). |
| **Claude Code** | [hooks-claude.json](hooks-claude.json) | Copy/merge the `"hooks"` block into `.claude/settings.json` (project) or `~/.claude/settings.json` (global). |
| **OpenCode / Codex / pi / other agents** | CLI fallback (no JSON hook needed) | Add a 2-line reminder in `AGENTS.md`: run `adlc-gate hook session-start` at start, `adlc-gate run ...` after edits, and `adlc-gate hook stop` before finishing. |

> Keep `hooks-example.json` (Claude-compatible) only for backwards compatibility; prefer `hooks-agy.json` or
> `hooks-claude.json`. Never put slow full test suites, Playwright, or `cs scan` inside `PostToolUse`.
