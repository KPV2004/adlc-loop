use std::process::{Command, Output};

fn dispatch(depth: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
        .args(["dispatch", "--research", depth, "--json"])
        .output()
        .unwrap()
}

#[test]
fn deep_research_assigns_three_read_only_jobs_and_one_synthesis() {
    let output = dispatch("deep");
    assert!(output.status.success());
    let plan = String::from_utf8(output.stdout).unwrap();
    assert!(plan.contains(r#""mode":"subagents","parallel":true"#));
    assert_eq!(plan.matches(r#""read_only":true"#).count(), 3);
    for role in ["product", "technical", "architecture"] {
        assert!(plan.contains(&format!(r#""role":"{role}""#)));
    }
    assert!(plan.contains(r#""contract":"Return findings"#));
    assert!(plan.contains(r#""synthesis":"Orchestrator only"#));
}

#[test]
fn smaller_research_stays_inline() {
    for depth in ["local", "focused"] {
        let output = dispatch(depth);
        assert!(output.status.success());
        let plan = String::from_utf8(output.stdout).unwrap();
        assert!(plan.contains(r#""mode":"inline","parallel":false"#));
        assert!(plan.contains(r#""spawn":[]"#));
    }
}

#[test]
fn unknown_depth_is_a_usage_error() {
    assert_eq!(dispatch("extreme").status.code(), Some(2));
}
