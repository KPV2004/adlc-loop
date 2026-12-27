# Evaluate and revise a local skill

Compare a Markdown baseline with explicit revisions, a generated candidate or both. Keep the baseline under version control. Only use reviewed datasets, reports and trusted model commands. This tool handles project-local trials. Promotion to shared installations requires a separate decision.

## Offline example

From the source checkout, copy the baseline into a disposable file. The two sample runners simulate different behaviors without loading a model or using network access.

```sh
mkdir -p .adlc
cp examples/optimization/original.md .adlc/trial.md
adlc-gate optimize compare --baseline .adlc/trial.md \
  --cases examples/optimization/golden.json \
  --holdout examples/optimization/holdout.json \
  --candidate examples/optimization/candidate.md --auto \
  --model 'default=python3 examples/optimization/fixture.py' \
  --model 'strict=python3 examples/optimization/fixture.py --strict' \
  --repeat 2 --json
```

Inspect `.adlc/optimization.json` and read the selected file. Apply only after reviewing the diff and all unresolved failures. Run the project gates and repeat the comparison on independent tasks before adopting the change.

```sh
adlc-gate optimize apply --target .adlc/trial.md
adlc-gate optimize rollback --target .adlc/trial.md
```

## Golden cases and models

Each JSON array item requires a unique ID, a string input and either exact expected stdout (including newlines) or a nonempty substring in `contains`. A reviewed `hint` can suggest a reusable instruction. Avoid pasting case-specific answers or secrets into hints. A holdout uses distinct IDs and contributes to scoring only. Its hints never feed generation. Keep a separate unseen suite for final verification.

For each model, pass a unique label and an explicit executable with fixed arguments using `--model 'label=/path/to/adapter --model fixed-version'`. The evaluator invokes the adapter without a shell. The adapter reads the Markdown file named by ADLC_SKILL_PATH as its instructions and consumes UTF-8 input from stdin. It writes only the reply to stdout. A nonzero exit or timeout aborts the experiment. The default timeout is 60 seconds per call and the default repeat count is three. Pin sampling settings and log provider versions separately. Runners have the caller's permissions and environment. Use isolated adapters with synthetic data unless external processing is authorized.

## Selection and recovery

1. Measure baseline passes per case and model. With `--auto`, collect unique hints from failed training cases and append them as a guidance section under `.adlc/candidates/`. Supply multiple `--candidate` paths for alternative approaches.
2. Compare each candidate on identical inputs. Selection requires a positive total gain and no drop for any model and case. Ties favor the first eligible candidate. Gains may coexist with unresolved failures. This heuristic does not establish statistical significance.
3. Exit 0 indicates a selection or successful change. Exit 1 means no candidate qualified. Exit 2 indicates an error. Ignore older reports after errors. The report stores digests and pass counts. It does not authenticate authorship.
4. Apply checks the baseline, selected file and dataset digests, records the prior contents in `.adlc/versions/` and atomically replaces the local target. Rollback uses the current version digest to find its predecessor and verifies the backup before restoration. Unknown edits block rollback. Keep the version directory and serialize all edits during changes.
