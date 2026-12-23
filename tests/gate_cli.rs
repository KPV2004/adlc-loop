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
