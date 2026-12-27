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
