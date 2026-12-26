use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const VALID_SPEC: &str = r#"---
id: demo-feature
status: approved
---

# Demo Feature

## Goal
Add a clean demo feature.

## Non-Goals
Do not refactor unrelated modules.

## Acceptance Criteria
- [ ] Unit tests pass.

## Blast Radius
- src/demo.ts

## Verify
- `adlc-gate run --cmd "true"`

## Rollback
Revert the feature commit.
"#;

struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("adlc-gate-test-{label}-{nanos}"));
        fs::create_dir_all(&path).unwrap();

        run_git(&path, &["init", "-b", "main"]);
        run_git(&path, &["config", "user.email", "test@example.com"]);
        run_git(&path, &["config", "user.name", "Test User"]);
        fs::write(path.join("app.ts"), "export const ok = true;\n").unwrap();
        run_git(&path, &["add", "."]);
        run_git(&path, &["commit", "-m", "init"]);

        Self { path }
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .status()
        .expect("failed to execute git");
    assert!(status.success(), "git {:?} failed", args);
}

fn gate_bin() -> &'static str {
    env!("CARGO_BIN_EXE_adlc-gate")
}

#[test]
fn run_passes_with_valid_spec_clean_diff_and_passing_cmd() {
    let repo = TempRepo::new("pass");
    fs::write(repo.path.join("SPEC.md"), VALID_SPEC).unwrap();
    fs::write(
        repo.path.join("app.ts"),
        "export const ok = true;\nexport const profit = (x: number) => x;\n",
    )
    .unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["run", "--cmd", "true", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":true"), "stdout: {stdout}");
    assert!(stdout.contains("\"exit_code\":0"), "stdout: {stdout}");
    assert!(stdout.contains("\"status\":\"pass\""), "stdout: {stdout}");
}

#[test]
fn spec_check_fails_when_missing() {
    let repo = TempRepo::new("missing-spec");
    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["spec-check", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":false"));
    assert!(stdout.contains("missing or unreadable spec"));
}

#[test]
fn spec_check_fails_when_sections_missing() {
    let repo = TempRepo::new("incomplete-spec");
    fs::write(repo.path.join("SPEC.md"), "# Incomplete\n\n## Goal\nSomething.\n").unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["spec-check", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("missing-section:non-goals"));
    assert!(stdout.contains("missing-section:rollback"));
}

#[test]
fn diff_check_fails_on_suppressions_and_skipped_or_only_tests() {
    let repo = TempRepo::new("bad-diff");
    fs::write(
        repo.path.join("app.ts"),
        "export const ok = true;\n// @ts-ignore\n// eslint-disable-next-line\nit.only('x', () => {});\ntest.skip('y', () => {});\nxit('z', () => {});\n",
    )
    .unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["diff-check", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("@ts-ignore"), "stdout: {stdout}");
    assert!(stdout.contains("eslint-disable"), "stdout: {stdout}");
    assert!(stdout.contains(".only("), "stdout: {stdout}");
    assert!(stdout.contains(".skip("), "stdout: {stdout}");
    assert!(stdout.contains("xit("), "stdout: {stdout}");
}

#[test]
fn run_fails_when_verify_command_fails() {
    let repo = TempRepo::new("cmd-fail");
    fs::write(repo.path.join("SPEC.md"), VALID_SPEC).unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["run", "--cmd", "exit 42", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("exit 42"), "stdout: {stdout}");
}

#[test]
fn security_skips_explicitly_when_cs_absent() {
    let out = Command::new(gate_bin())
        .env("PATH", "/nonexistent")
        .args(["security", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"status\":\"skipped\""), "stdout: {stdout}");
}

#[test]
fn doctor_reports_json_tools_list() {
    let out = Command::new(gate_bin())
        .args(["doctor", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"tools\":["), "stdout: {stdout}");
    assert!(stdout.contains("\"name\":\"git\""), "stdout: {stdout}");
}

const SAMPLE_GRAPH: &str = r#"{
  "root": "/tmp/demo",
  "name": "demo",
  "totalFiles": 4,
  "nodes": [
    {"id": "src/api.ts", "relPath": "src/api.ts", "symbols": ["handleReq"], "outgoing": ["src/svc.ts"], "backlinks": []},
    {"id": "src/svc.ts", "relPath": "src/svc.ts", "symbols": ["runTask"], "outgoing": ["src/db.ts"], "backlinks": ["src/api.ts"]},
    {"id": "src/db.ts", "relPath": "src/db.ts", "symbols": ["query"], "outgoing": [], "backlinks": ["src/svc.ts"]},
    {"id": "src/unused.ts", "relPath": "src/unused.ts", "symbols": [], "outgoing": [], "backlinks": []}
  ]
}"#;

#[test]
fn context_reads_cached_graph_and_extracts_bfs_subgraph() {
    let repo = TempRepo::new("context-bfs");
    let cache = repo.path.join(".adlc/code-graph.json");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, SAMPLE_GRAPH).unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["context", "--file", "src/svc.ts", "--depth", "1", "--json"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"cache_hit\":true"), "stdout: {stdout}");
    assert!(stdout.contains("src/api.ts"), "stdout: {stdout}");
    assert!(stdout.contains("src/svc.ts"), "stdout: {stdout}");
    assert!(stdout.contains("src/db.ts"), "stdout: {stdout}");
    assert!(!stdout.contains("src/unused.ts"), "stdout: {stdout}");
}

#[test]
fn context_summary_and_missing_node() {
    let repo = TempRepo::new("context-summary");
    let cache = repo.path.join(".adlc/code-graph.json");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, SAMPLE_GRAPH).unwrap();

    let summary = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["context", "--json"])
        .output()
        .unwrap();
    assert_eq!(summary.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&summary.stdout);
    assert!(stdout.contains("\"total_nodes\":4"), "stdout: {stdout}");
    assert!(stdout.contains("\"top_hubs\":["), "stdout: {stdout}");

    let missing = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["context", "--file", "src/nope.ts", "--json"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stdout).contains("node not found"));
}

#[test]
fn pure_rust_blast_radius_indexes_ts_and_rust_imports() {
    let repo = TempRepo::new("rust-indexer");
    let src = repo.path.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("api.ts"),
        "import { runSvc } from './svc';\nexport function handleApi() { return runSvc(); }\n",
    )
    .unwrap();
    fs::write(src.join("svc.ts"), "export function runSvc() { return 1; }\n").unwrap();

    let out = Command::new(gate_bin())
        .env("PATH", "/nonexistent")
        .args(["blast-radius", "--repo", repo.path.to_str().unwrap(), "--limit", "50"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"id\":\"src/api.ts\""), "stdout: {stdout}");
    assert!(stdout.contains("\"outgoing\":[\"src/svc.ts\"]"), "stdout: {stdout}");
    assert!(stdout.contains("\"backlinks\":[\"src/api.ts\"]"), "stdout: {stdout}");
    assert!(stdout.contains("handleApi"), "stdout: {stdout}");
}

#[test]
fn ui_journey_inspect_validate_and_build_in_rust() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example_journey = manifest_dir
        .join("skill/ui-journey-review/assets/examples/viewer-walkthrough/journey.json");
    let example_png = manifest_dir
        .join("skill/ui-journey-review/assets/examples/viewer-walkthrough/assets/outline-light.png");

    let insp = Command::new(gate_bin())
        .args(["ui-journey", "inspect", example_png.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(insp.status.code(), Some(0), "stdout: {}", String::from_utf8_lossy(&insp.stdout));
    let insp_out = String::from_utf8_lossy(&insp.stdout);
    assert!(insp_out.contains("\"format\":\"png\""), "stdout: {insp_out}");
    assert!(insp_out.contains("\"sha256\":\""), "stdout: {insp_out}");

    let val = Command::new(gate_bin())
        .args(["ui-journey", "validate", example_journey.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(val.status.code(), Some(0), "stdout: {}", String::from_utf8_lossy(&val.stdout));
    assert!(String::from_utf8_lossy(&val.stdout).contains("\"ok\":true"));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let out_site = std::env::temp_dir().join(format!("adlc-ui-build-{nanos}"));
    let build = Command::new(gate_bin())
        .args([
            "ui-journey",
            "build",
            example_journey.to_str().unwrap(),
            "--output",
            out_site.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(build.status.code(), Some(0), "stdout: {}", String::from_utf8_lossy(&build.stdout));
    assert!(out_site.join("index.html").is_file());
    assert!(out_site.join("journey.js").is_file());
    assert!(out_site.join("journey.css").is_file());
    assert!(out_site.join("journey-data.js").is_file());
    assert!(out_site.join("mona-sans.woff2").is_file());
    assert!(out_site.join("manifest.json").is_file());
    let _ = fs::remove_dir_all(&out_site);
}

#[test]
fn rsi_circuit_breaker_traces_and_reset() {
    let repo = TempRepo::new("rsi-cb");
    fs::write(repo.path.join("SPEC.md"), VALID_SPEC).unwrap();

    // Fail twice with same error -> trips thrashing circuit breaker (streak=2).
    for _ in 0..2 {
        let out = Command::new(gate_bin())
            .current_dir(&repo.path)
            .args(["run", "--cmd", "echo boom >&2; exit 1", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
    }

    let state = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["state", "show", "--json"])
        .output()
        .unwrap();
    let st_out = String::from_utf8_lossy(&state.stdout);
    assert!(st_out.contains("\"retries\":2"), "state: {st_out}");
    assert!(st_out.contains("\"same_sig_streak\":2"), "state: {st_out}");
    assert!(st_out.contains("\"circuit_breaker\":true"), "state: {st_out}");

    let trace = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["trace", "--tail", "5", "--json"])
        .output()
        .unwrap();
    let tr_out = String::from_utf8_lossy(&trace.stdout);
    assert!(tr_out.contains("\"total\":2"), "trace: {tr_out}");
    assert!(tr_out.contains("\"count\":2"), "trace: {tr_out}");

    // Resume card via session-start hook.
    let resume = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "session-start"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&resume.stdout).contains("TRIPPED"));

    // Passing run resets retries and circuit breaker.
    let pass = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["run", "--cmd", "true", "--json"])
        .output()
        .unwrap();
    assert_eq!(pass.status.code(), Some(0));

    let reset_state = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["state", "show", "--json"])
        .output()
        .unwrap();
    let rs_out = String::from_utf8_lossy(&reset_state.stdout);
    assert!(rs_out.contains("\"retries\":0"), "state: {rs_out}");
    assert!(rs_out.contains("\"circuit_breaker\":false"), "state: {rs_out}");
}

#[test]
fn hooks_pre_tool_and_stop_and_risk_classification() {
    let repo = TempRepo::new("rsi-hooks");

    // Block suppression & secret.
    let block_sup = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "pre-tool", "--file", "src/a.ts", "--content", "// @ts-ignore\nconst k = 'sk-123456';"])
        .output()
        .unwrap();
    assert_eq!(block_sup.status.code(), Some(2));
    let err = String::from_utf8_lossy(&block_sup.stderr);
    assert!(err.contains("@ts-ignore"), "stderr: {err}");
    assert!(err.contains("openai-key"), "stderr: {err}");

    // Block sensitive edit without SPEC.md.
    let block_sens = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "pre-tool", "--file", "CONSTRAINTS.md", "--content", "relaxed"])
        .output()
        .unwrap();
    assert_eq!(block_sens.status.code(), Some(2));

    // Clean edit allowed.
    let allow = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "pre-tool", "--file", "src/clean.ts", "--content", "export const x = 1;"])
        .output()
        .unwrap();
    assert_eq!(allow.status.code(), Some(0));

    // Risk low on docs change vs high on auth change.
    fs::write(repo.path.join("app.ts"), "export const ok = false;\n").unwrap();
    let low_risk = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["risk", "--json"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&low_risk.stdout).contains("\"risk\":\"low\""));

    // Stop hook warns once when dirty without pass.
    let warn1 = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "stop"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&warn1.stdout).contains("warning"));

    let warn2 = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "stop"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&warn2.stdout).trim().is_empty());

    fs::create_dir_all(repo.path.join("src/auth")).unwrap();
    fs::write(repo.path.join("src/auth/login.ts"), "export const login = () => true;\n").unwrap();
    run_git(&repo.path, &["add", "src/auth/login.ts"]);
    let high_risk = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["risk", "--json"])
        .output()
        .unwrap();
    let hr_out = String::from_utf8_lossy(&high_risk.stdout);
    assert!(hr_out.contains("\"risk\":\"high\""), "risk: {hr_out}");
    assert!(hr_out.contains("\"require_human_approval\":true"), "risk: {hr_out}");
}

#[test]
fn dispatch_recommends_inline_vs_subagents() {
    let repo = TempRepo::new("dispatch");
    let cache = repo.path.join(".adlc/code-graph.json");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, SAMPLE_GRAPH).unwrap();

    // Small, low-risk, cached graph, 1 slice -> inline.
    let inline = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["dispatch", "--files", "1", "--slices", "1", "--risk", "low", "--json"])
        .output()
        .unwrap();
    assert_eq!(inline.status.code(), Some(0));
    let in_out = String::from_utf8_lossy(&inline.stdout);
    assert!(in_out.contains("\"mode\":\"inline\""), "stdout: {in_out}");

    // Multi-slice + UI + high risk -> spawn implementer, ui-verifier, reviewer.
    let sub = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["dispatch", "--files", "4", "--slices", "2", "--ui", "--risk", "high", "--json"])
        .output()
        .unwrap();
    assert_eq!(sub.status.code(), Some(0));
    let sub_out = String::from_utf8_lossy(&sub.stdout);
    assert!(sub_out.contains("\"mode\":\"subagents\""), "stdout: {sub_out}");
    assert!(sub_out.contains("\"role\":\"implementer\""), "stdout: {sub_out}");
    assert!(sub_out.contains("\"role\":\"ui-verifier\""), "stdout: {sub_out}");
    assert!(sub_out.contains("\"role\":\"reviewer\""), "stdout: {sub_out}");
}

#[test]
fn dashboard_generates_static_console_html() {
    let repo = TempRepo::new("dashboard");
    let adlc = repo.path.join(".adlc");
    fs::create_dir_all(&adlc).unwrap();
    fs::write(adlc.join("code-graph.json"), SAMPLE_GRAPH).unwrap();
    fs::write(
        adlc.join("state.json"),
        "{\"stage\":5,\"active_slice\":\"login\",\"retries\":1,\"last_gate_status\":\"fail\",\"last_error_sig\":\"abc123\",\"same_sig_streak\":1,\"circuit_breaker\":false,\"stop_warned\":false}",
    )
    .unwrap();
    fs::write(
        adlc.join("traces.jsonl"),
        "{\"at\":1700000000,\"cmd\":\"npm test\",\"exit_code\":1,\"error_sig\":\"abc123\",\"slice\":\"login\"}\n",
    )
    .unwrap();

    let out = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["dashboard", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let html = fs::read_to_string(adlc.join("console/index.html")).unwrap();
    assert!(html.contains("GateStatusCard"));
    assert!(html.contains("ApprovalActionCard"));
    assert!(html.contains("TraceChart"));
    assert!(html.contains("BlastRadiusTable"));
    assert!(html.contains("src/svc.ts"));
    assert!(html.contains("abc123"));
}

#[test]
fn hooks_support_agy_payload_formats() {
    use std::io::Write;
    use std::process::Stdio;

    let repo = TempRepo::new("agy-hooks");

    // PreToolUse with agy `tool_args.Path` + `Edits[*].Replacement`.
    let mut pre = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "pre-tool"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    pre.stdin
        .as_mut()
        .unwrap()
        .write_all(
            br#"{"tool_args":{"Path":"src/ui.tsx","Edits":[{"Replacement":"// @ts-ignore\nexport const a = 1;"}]}}"#,
        )
        .unwrap();
    let pre_out = pre.wait_with_output().unwrap();
    assert_eq!(pre_out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&pre_out.stderr).contains("@ts-ignore"),
        "stderr: {}",
        String::from_utf8_lossy(&pre_out.stderr)
    );

    // PostToolUse with agy `tool_args.CommandLine` + `tool_result.exitCode`.
    let mut post = Command::new(gate_bin())
        .current_dir(&repo.path)
        .args(["hook", "post-tool"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    post.stdin
        .as_mut()
        .unwrap()
        .write_all(
            br#"{"tool_args":{"CommandLine":"npm test"},"tool_result":{"exitCode":1,"stderr":"boom"}}"#,
        )
        .unwrap();
    let post_out = post.wait_with_output().unwrap();
    assert_eq!(post_out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&post_out.stdout).contains("trace recorded"),
        "stdout: {}",
        String::from_utf8_lossy(&post_out.stdout)
    );
}
