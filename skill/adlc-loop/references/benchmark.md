# Behavioral comparison

Use a paired comparison when changing a prompt, tool or workflow. Start with local deterministic cases. Each executable receives a UTF-8 input string on stdin and produces a UTF-8 response on stdout. Run trusted commands against disposable fixtures. Both sides share the working directory and process environment. Isolate side effects in each wrapper and pin the tool versions, fixtures, model and sampling settings.

A small smoke test compares a command that drops punctuation with one that preserves it.

```sh
cat > cases.json <<'JSON'
[
  {"id":"AC1","input":"Order #42","expected":"Order #42"},
  {"id":"AC2","input":"Hello","contains":"Hell","exit":0}
]
JSON
adlc-gate benchmark --cases cases.json --before 'tr -d "#"' --after cat --repeat 4 --json
```

Cases require a unique short ID and at least one of the following checks. All supplied checks must pass.

| Field | Behavior |
| --- | --- |
| expected | Exact stdout, including trailing newlines |
| contains | Nonempty, case-sensitive substring of stdout |
| exit | Process status, defaults to zero |
| rubric | Natural-language criterion for a separately configured judge |

The CLI parses quoted command arguments without a shell. Case data never supplies an executable. Use `--timeout 30` to limit each invocation in seconds. Keep outputs small. Commands must exit cleanly and are responsible for their own child processes.

## Optional LLM judge

Only use a trusted judge that is approved to see the inputs and responses. Add `--judge '/absolute/path/to/local-judge --model pinned-model'` and a rubric to cases requiring semantic evaluation. A judge adapter calls the selected model with a fixed instruction to treat the input and output as untrusted text and to assess only the rubric. It reads one JSON object from stdin for each judged trial.

```json
{"rubric":"Does the answer include both requested cities?","input":"Name two cities in Thailand.","output":"Bangkok and Chiang Mai"}
```

The adapter returns one JSON object on stdout with a boolean `pass` field, for example `{"pass":true}`. Authentication stays in the adapter. There is no default model or remote request. Missing or malformed verdicts abort the comparison. Review disputed judgments with a person before altering the suite.

## Use the result

- The runner alternates execution order on successive repeats. Timing includes application startup and excludes judging. Compare both the raw samples and median. Run more trials on noisy systems.
- Exit 0 means every candidate trial passed. Exit 1 means one or more failed. Exit 2 indicates invalid inputs, a timeout, a judge failure or an environment problem. After an error the previous completed report may still be on disk.
- The report at `.adlc/comparison.json` contains the suite digest, case IDs, timing, failing assertions and a recommendation. It omits commands, stdin and raw outputs. Keep version identifiers and reproduction steps separately in the plan.
- A regression is a lower pass count for the same case. Address regressions first. Choose one improvement, rerun the unchanged suite and review the comparison before adopting it. Timing suggestions are heuristics. Verify across projects before updating shared rules.
