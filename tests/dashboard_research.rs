use std::{
    fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn render(root: &Path) -> String {
    let status = Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
        .current_dir(root)
        .arg("dashboard")
        .status()
        .unwrap();
    assert!(status.success());
    fs::read_to_string(root.join(".adlc/console/index.html")).unwrap()
}

#[test]
fn research_console_is_optional_escaped_and_read_only() {
    let root = std::env::temp_dir().join(format!(
        "gate-console-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dir = root.join(".adlc");
    fs::create_dir_all(&dir).unwrap();
    let empty = render(&root);
    assert!(empty.contains("No recorded runs"));
    fs::write(root.join("RESEARCH.tsv"),"R1\tAC1\tHow many?\t<src>\tv1\tTest counts\tInspect\t1\nR2\tAC2\tWorks?\tfile\tv1\tDetect\tInspect\tyes\n").unwrap();
    fs::write(dir.join("actual.tsv"), "R1\t1\nR2\tprivate").unwrap();
    fs::write(
        dir.join("metrics.tsv"),
        "1\t0\t100\tnone\t<agent>\n2\t1\t150\teval-R2\t<agent>\n",
    )
    .unwrap();
    fs::write(dir.join("comparison.json"),r#"{"before":{"runs":2,"passed":1,"median_ms":0.9},"after":{"runs":2,"passed":2,"median_ms":10},"recommendation":"<tip>","regressions":["R1"]}"#).unwrap();
    fs::write(
        dir.join("lessons.json"),
        r#"{"results":[{"path":"<page>","line":7,"excerpt":"<script>"}]}"#,
    )
    .unwrap();
    fs::write(
        dir.join("research-history.tsv"),
        "42\t<question>\t<link>\t<status>",
    )
    .unwrap();
    let html = render(&root);
    assert!(html.contains("0.900 ms median"));
    for s in [
        "50%",
        "125 ms",
        "Match",
        "Regression",
        "2/2 passed",
        "eval-R2",
        "L7",
    ] {
        assert!(html.contains(s), "{s}");
    }
    for s in [
        "src", "agent", "tip", "page", "script", "question", "link", "status",
    ] {
        assert!(html.contains(&format!("&lt;{s}&gt;")), "{s}");
    }
    assert!(!html.contains("<script>"));
    assert!(!html.contains("private"));
    assert_eq!(
        fs::read_to_string(dir.join("actual.tsv")).unwrap(),
        "R1\t1\nR2\tprivate"
    );
    fs::remove_dir_all(root).unwrap();
}
