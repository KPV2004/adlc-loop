# Usage and feedback

Use `adlc-gate observe --import events.jsonl --prices rates.json --json` from the project root. No model or service is started. Import only approved, sanitized provider usage and monitoring exports. Keep .adlc private. Example JSON Lines with invented labels and counts follow.

```jsonl
{"kind":"usage","release":"v2","id":"call-1","agent":"worker","stage":"test","model":"sample","input_tokens":500,"output_tokens":70,"latency_ms":430}
{"kind":"incident","release":"v2","id":"bug-8","topic":"retry-count","severity":"high"}
{"kind":"feedback","release":"v2","id":"ux-2","topic":"slow-list","severity":"low"}
{"kind":"resolved","release":"v3","id":"bug-8","check":"test_repeated_event"}
```

Use short non-sensitive labels, unique IDs and low, medium or high severity. Resolutions refer to an existing open ID and name a verified check. Repeated identical events are ignored. Conflicting IDs are rejected. Avoid concurrent imports. The ledger stores only selected fields, never raw logs or prompts. Use a fresh ID for a reopened issue.

A sample price file is `{"sample":{"input":1,"output":5}}`. Set both rates in USD per million tokens from your own contract. The priced subtotal excludes unknown rates. The report recomputes cost using the supplied rates on each invocation. Use distinct model labels for different pricing periods. Latency sums per-call duration and can exceed elapsed time for concurrent requests.

Run `adlc-gate observe` to refresh the local summary and `adlc-gate dashboard` to display it. Investigate each incident, reproduce it in a fixture, add the test to the plan, verify the fix and then import a resolution. Only archive general lessons in the wiki. This is an import workflow, with no persistent monitoring daemon.

## Automatic Codex session counts

Use `adlc-gate observe --codex-current --json` for the active Codex thread. Set `ADLC_CAPTURE_USAGE=codex` for a stateful `adlc-gate run` to refresh the same ledger after verification. Set `ADLC_PRICES` to a trusted pricing file for automatic refreshes. No model is called. Missing telemetry prints a warning without changing the gate outcome. No-state runs never capture.

The adapter needs CODEX_THREAD_ID and one matching rollout under CODEX_HOME/sessions (default ~/.codex/sessions). It reads only the named thread file, retaining model labels and cumulative usage differences. Each difference is keyed by a digest of the thread and counters. Replays deduplicate, counter resets fail and incomplete trailing lines wait for the next refresh. It does not retain prompts or tool output. Counts cover the entire conversation, possibly including multiple projects. They represent usage events, not necessarily individual requests. Use a dedicated thread per project for attribution and avoid adding the same thread across repositories.

Cache reads and writes count toward total input. Include cached_input and cache_write_input rates in the model entry whenever those counters are nonzero. Missing rates make an event unpriced. The priced subtotal alone is not the total bill. Latency unavailable in usage events remains unknown.

## Other agent hooks

Pipe sanitized per-call JSON Lines to `adlc-gate observe --agent-stdin`. The integration must supply one unique ID per call and normalize provider counts to the following shape. Lines without usage are ignored. For providers reporting cache counts separately, include them in the input total. Do not feed cumulative events to this interface.

```json
{"id":"build-004","agent":"cli","model":"example","release":"v2","stage":"build","usage":{"input_tokens":420,"cached_input_tokens":100,"output_tokens":20},"latency_ms":830}
```

Use a single writer to each project ledger. Review the [production health guide](monitor.md) for incident imports.
