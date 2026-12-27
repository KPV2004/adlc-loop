# Production health feedback

Run from the project root against an approved local export of sanitized health checks. The adapter accepts a regular JSON Lines file outside `.adlc`. It reads the file in order, without starting a daemon or connecting to the application. Configure the application or monitoring system separately to supply this file.

## Input

Use one complete JSON object per line. Use globally unique event IDs and stable, non-sensitive release and topic labels. Allowed label characters are ASCII letters, digits, dots, underscores and hyphens, up to 80 characters. Successful checks need a named probe. Keep personal identifiers, tokens, request bodies and stack traces out of exports. The adapter ignores additional fields.

Example `health.jsonl` with synthetic data

```jsonl
{"id":"s1","release":"v1","topic":"checkout","status":"error"}
{"id":"s2","release":"v1","topic":"checkout","status":"error"}
{"id":"s3","release":"v1","topic":"checkout","status":"error"}
{"id":"s4","release":"v1","topic":"checkout","status":"ok","check":"checkout_probe"}
{"id":"s5","release":"v1","topic":"checkout","status":"ok","check":"checkout_probe"}
```

## Run and review

```sh
adlc-gate monitor --source health.jsonl --json &&
adlc-gate observe --import .adlc/monitor.jsonl --json
```

This example emits one incident and one resolution. For bounded watching, add `--watch 12 --interval 5` to monitor for twelve polls five seconds apart. Exports refresh when transitions occur. Import into observe after completion. For ongoing feedback, schedule the two-command sequence at a suitable interval using an existing job runner. Use one writer per project.

- Each release and topic has independent counters. Three consecutive errors open one incident. Two consecutive successful samples from the same probe close it. Override using `--threshold`, `--recover` and `--severity low|medium|high`. Defaults are 3, 2 and high. Keep the policy stable across polls.
- Recovery indicates successful probes for that release. It does not establish a permanent fix. New releases do not close prior incidents. Review outstanding incidents and record verified cross-release fixes separately.
- The process exits 0 after clean processing even when incidents remain. Inspect `open` in the JSON summary for active incidents. Exit 2 indicates a configuration, input or storage error. Invalid samples and conflicting reuse of IDs invalidate the current poll. Earlier successful polls remain committed. An unfinished line is deferred during watch and must be valid at the final poll.
- Each poll scans a snapshot of the file. Rotate exports between polls after processing. Repeating supported fields is safe. Avoid large unbounded log streams. Lines may be at most 64 KiB. Deduplication storage grows with unique samples.

## Artifacts

- `.adlc/monitor.sqlite3` stores sample digests, grouping counters and normalized transitions. Keep this private database with the project to preserve deduplication and incident identity.
- `.adlc/monitor.jsonl` contains the full transition history in observe format. Repeated imports are idempotent.
- `.adlc/regression-plan.json` lists affected releases, topics and suggested checks. Reproduce incidents in an isolated fixture and record assertions in the project plan. Review fixes and durable lessons before updating shared documentation.

Exports are rebuilt from the database on the next successful run if interrupted. No raw sample IDs or arbitrary log content are copied to the artifacts.
