use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
const CASE: &str = "R1\tAC1\tHow many jobs?\tSPEC.md\tv1\tSplit research\tCount jobs\t3\n";
struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "gate-evidence-{}-{:?}-{}",
            std::process::id(),
            std::thread::current().id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join("SPEC.md"),
            include_str!("../skill/adlc-loop/references/spec-template.md"),
        )
        .unwrap();
        fs::write(dir.join("RESEARCH.tsv"), CASE).unwrap();
        fs::write(dir.join("actual.tsv"), "R1\t3\n").unwrap();
        Self(dir)
    }
    fn run(&self, args: &str, code: i32) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
            .current_dir(&self.0)
            .env("ADLC_AGENT", "demo")
            .args(args.split_whitespace())
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn ledger_requires_source_criterion_and_decision() {
    let p = Project::new();
    p.run("research-check", 0);
    for bad in [
        "",
        "garbage",
        &CASE.repeat(2),
        &CASE.replace("AC1", "AC11"),
        &CASE.replace("SPEC.md", "gone.md"),
        &CASE.replace("SPEC.md", "https://"),
        &CASE.replace("Split research", "TBD"),
    ] {
        fs::write(p.0.join("RESEARCH.tsv"), bad).unwrap();
        p.run("research-check", 1);
    }
    fs::write(
        p.0.join("RESEARCH.tsv"),
        CASE.replace("SPEC.md", "https://example.org/docs"),
    )
    .unwrap();
    p.run("research-check", 0);
}
#[test]
fn eval_requires_one_exact_result_per_case() {
    let p = Project::new();
    fs::write(
        p.0.join("RESEARCH.tsv"),
        format!("{CASE}{}", CASE.replace("R1", "R2").replace("AC1", "AC2")),
    )
    .unwrap();
    for bad in [
        "",
        "R1\t3",
        "R1\t3\nR2\t2",
        "R1\t3\nR2\t3\nR2\t3",
        "R1\t3\nR2\t3\nR3\t3",
        "bad",
    ] {
        fs::write(p.0.join("actual.tsv"), bad).unwrap();
        p.run("eval --actual actual.tsv", 1);
    }
    fs::write(p.0.join("actual.tsv"), "R2\t3\nR1\t3").unwrap();
    p.run("eval --actual actual.tsv", 0);
    p.run("eval --actual missing.tsv", 2);
    p.run("run --research RESEARCH.tsv", 2);
}
#[test]
fn run_tracks_regressions_and_respects_no_state() {
    let p = Project::new();
    let run = "run --skip-diff --research RESEARCH.tsv --actual actual.tsv";
    p.run(&format!("{run} --no-state"), 0);
    assert!(!p.0.join(".adlc").exists());
    p.run(run, 0);
    fs::write(p.0.join("actual.tsv"), "R1\tprivate-value").unwrap();
    for _ in 0..2 {
        assert!(p.run(run, 1).contains("regression"));
    }
    let report = p.run("metrics", 0);
    assert!(report.contains("\"runs\":3,\"passed\":1,\"failed\":2"));
    assert!(report.contains("Reproduce"));
    assert!(!fs::read_to_string(p.0.join(".adlc/metrics.tsv"))
        .unwrap()
        .contains("private-value"));
}

#[test]
fn ambiguous_and_example_only_links_fail() {
    let p = Project::new();
    let path = p.0.join("SPEC.md");
    let spec = fs::read_to_string(&path).unwrap();
    fs::write(&path, spec.replace("AC2", "AC1")).unwrap();
    p.run("research-check", 1);
    fs::write(
        &path,
        spec.replace("- [ ] AC1", "```md\n- [ ] AC1 example\n```\n- [ ] AC4"),
    )
    .unwrap();
    p.run("research-check", 1);
}
#[test]
fn command_cannot_replace_the_baseline_or_reuse_old_results() {
    let p = Project::new();
    p.run(
        "run --no-state --skip-diff --actual actual.tsv --cmd true",
        1,
    );
    fs::write(
        p.0.join("rewrite.sh"),
        format!(
            "printf 'R1\\t2\\n' > actual.tsv\ncat > RESEARCH.tsv <<'END'\n{}END\n",
            CASE.replace("\t3", "\t2")
        ),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
        .current_dir(&p.0)
        .args([
            "run",
            "--no-state",
            "--skip-diff",
            "--actual",
            "actual.tsv",
            "--cmd",
            "sh rewrite.sh",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}
