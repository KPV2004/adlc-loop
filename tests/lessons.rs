use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn compiled_wiki_search_is_ranked_bounded_and_read_only() {
    let root = std::env::temp_dir().join(format!(
        "adlc-lessons-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for group in ["projects", "topics", "raw"] {
        fs::create_dir_all(root.join(group)).unwrap();
    }
    fs::write(root.join("raw/alpha.md"), "alpha secret").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("raw/alpha.md"), root.join("topics/alpha-link.md"))
        .unwrap();
    fs::write(root.join("topics/alpha.md"), "# Test\nALPHA \"ไทย\"").unwrap();
    for i in 0..10 {
        fs::write(root.join(format!("projects/{i}.md")), "Alpha").unwrap();
    }
    fs::write(
        root.join("projects/long.md"),
        format!("{}TERM", "ก".repeat(230)),
    )
    .unwrap();
    let search = |query: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
            .args(["lessons", "--wiki"])
            .arg(&root)
            .args(["--query", query, "--json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(search("term").contains("TERM"));
    let output = search("alpha");
    assert!(
        output.contains(r#"[{"path":"topics/alpha.md","line":2,"excerpt":"ALPHA \"ไทย\""}"#),
        "{output}"
    );
    assert_eq!(output.matches("\"path\"").count(), 8);
    assert!(!output.contains("secret"));
    assert!(search("absent").contains(r#""results":[]"#));
    assert_eq!(
        fs::read_to_string(root.join("topics/alpha.md")).unwrap(),
        "# Test\nALPHA \"ไทย\""
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn requires_nonempty_term() {
    let output = Command::new(env!("CARGO_BIN_EXE_adlc-gate"))
        .args(["lessons", "--query", " "])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}
