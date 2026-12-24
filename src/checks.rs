use std::fs;
use std::path::Path;
use std::process::Command;

use crate::json::{CheckResult, Finding};

const REQUIRED_SECTIONS: &[&str] = &[
    "goal",
    "non-goals",
    "acceptance criteria",
    "blast radius",
    "verify",
    "rollback",
];

struct DiffRule {
    pattern: &'static str,
    word_boundary_left: bool,
}

const DIFF_RULES: &[DiffRule] = &[
    DiffRule { pattern: "@ts-ignore", word_boundary_left: false },
    DiffRule { pattern: "@ts-nocheck", word_boundary_left: false },
    DiffRule { pattern: "eslint-disable", word_boundary_left: false },
    DiffRule { pattern: "biome-ignore", word_boundary_left: false },
    DiffRule { pattern: "# noqa", word_boundary_left: false },
    DiffRule { pattern: ".skip(", word_boundary_left: false },
    DiffRule { pattern: ".only(", word_boundary_left: false },
    DiffRule { pattern: "xit(", word_boundary_left: true },
    DiffRule { pattern: "xdescribe(", word_boundary_left: true },
    DiffRule { pattern: "fit(", word_boundary_left: true },
    DiffRule { pattern: "fdescribe(", word_boundary_left: true },
    DiffRule { pattern: "@pytest.mark.skip", word_boundary_left: false },
    DiffRule { pattern: "unittest.skip", word_boundary_left: false },
];

pub fn spec_check(spec_path: &Path) -> CheckResult {
    let name = "spec-check".to_string();
    let content = match fs::read_to_string(spec_path) {
        Ok(c) => c,
        Err(err) => {
            return CheckResult {
                name,
                status: "fail",
                detail: format!("missing or unreadable spec at {}: {}", spec_path.display(), err),
                findings: vec![],
            };
        }
    };

    if content.trim().is_empty() {
        return CheckResult {
            name,
            status: "fail",
            detail: format!("spec file is empty: {}", spec_path.display()),
            findings: vec![],
        };
    }

    let headings: Vec<String> = content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') {
                Some(trimmed.trim_start_matches('#').trim().to_ascii_lowercase())
            } else {
                None
            }
        })
        .collect();

    let missing: Vec<&str> = REQUIRED_SECTIONS
        .iter()
        .copied()
        .filter(|req| !headings.iter().any(|h| h.contains(req)))
        .collect();

    if !missing.is_empty() {
        return CheckResult {
            name,
            status: "fail",
            detail: format!(
                "{} missing required heading(s): {}",
                spec_path.display(),
                missing.join(", ")
            ),
            findings: missing
                .into_iter()
                .map(|m| Finding {
                    file: spec_path.display().to_string(),
                    line: 0,
                    pattern: format!("missing-section:{m}"),
                    text: format!("Expected markdown heading containing '{m}'"),
                })
                .collect(),
        };
    }

    CheckResult {
        name,
        status: "pass",
        detail: format!("{} exists and has all required sections", spec_path.display()),
        findings: vec![],
    }
}

pub fn diff_check(base: &str) -> CheckResult {
    let name = "diff-check".to_string();
    let output = match Command::new("git")
        .args(["diff", "--no-color", "--unified=0", base])
        .output()
    {
        Ok(o) => o,
        Err(err) => {
            return CheckResult {
                name,
                status: "error",
                detail: format!("failed to run git diff: {err}"),
                findings: vec![],
            };
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return CheckResult {
            name,
            status: "error",
            detail: format!("git diff --unified=0 {base} failed: {stderr}"),
            findings: vec![],
        };
    }

    let diff = String::from_utf8_lossy(&output.stdout);
    let findings = scan_diff(&diff);

    if !findings.is_empty() {
        return CheckResult {
            name,
            status: "fail",
            detail: format!(
                "found {} disallowed suppression or skipped/focused test addition(s)",
                findings.len()
            ),
            findings,
        };
    }

    CheckResult {
        name,
        status: "pass",
        detail: format!("clean git diff against {base}"),
        findings: vec![],
    }
}

pub fn find_diff_rule_matches(line: &str) -> Vec<&'static str> {
    let mut matched = Vec::new();
    for rule in DIFF_RULES {
        if line_matches(line, rule) {
            matched.push(rule.pattern);
        }
    }
    matched
}

pub fn scan_diff(diff: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut current_file = String::new();
    let mut next_line: usize = 0;

    for raw in diff.lines() {
        if let Some(path) = raw.strip_prefix("+++ b/") {
            current_file = path.to_string();
            continue;
        }
        if raw.starts_with("+++ /dev/null") {
            current_file.clear();
            continue;
        }
        if raw.starts_with("@@ ") {
            if let Some(start) = parse_hunk_new_start(raw) {
                next_line = start;
            }
            continue;
        }
        if let Some(added) = raw.strip_prefix('+') {
            if raw.starts_with("+++") {
                continue;
            }
            let line_no = next_line;
            next_line += 1;
            if current_file.is_empty() {
                continue;
            }
            for pattern in find_diff_rule_matches(added) {
                findings.push(Finding {
                    file: current_file.clone(),
                    line: line_no,
                    pattern: pattern.to_string(),
                    text: added.trim().to_string(),
                });
            }
        }
    }

    findings
}

fn parse_hunk_new_start(header: &str) -> Option<usize> {
    // Format: @@ -old_start,old_len +new_start,new_len @@
    let plus_part = header.split(' ').find(|part| part.starts_with('+'))?;
    let start_str = plus_part.trim_start_matches('+').split(',').next()?;
    start_str.parse::<usize>().ok()
}

fn line_matches(line: &str, rule: &DiffRule) -> bool {
    let mut search_from = 0;
    while let Some(rel) = line[search_from..].find(rule.pattern) {
        let idx = search_from + rel;
        if !rule.word_boundary_left {
            return true;
        }
        let ok_left = if idx == 0 {
            true
        } else {
            let prev = line[..idx].chars().next_back().unwrap_or(' ');
            !(prev.is_ascii_alphanumeric() || prev == '_')
        };
        if ok_left {
            return true;
        }
        search_from = idx + rule.pattern.len();
    }
    false
}

pub fn run_cmd(cmd: &str) -> CheckResult {
    let name = "verify-cmd".to_string();
    let output = {
        #[cfg(windows)]
        {
            Command::new("cmd").args(["/C", cmd]).output()
        }
        #[cfg(not(windows))]
        {
            Command::new("sh").args(["-c", cmd]).output()
        }
    };

    let output = match output {
        Ok(o) => o,
        Err(err) => {
            return CheckResult {
                name,
                status: "error",
                detail: format!("failed to run command `{cmd}`: {err}"),
                findings: vec![],
            };
        }
    };

    if output.status.success() {
        return CheckResult {
            name,
            status: "pass",
            detail: format!("command passed: `{cmd}`"),
            findings: vec![],
        };
    }

    let code = output.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{}\n{}", stdout.trim(), stderr.trim());
    let tail: Vec<&str> = combined
        .lines()
        .filter(|l| !l.trim().is_empty())
        .rev()
        .take(5)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let detail = if tail.is_empty() {
        format!("command failed (exit {code}): `{cmd}`")
    } else {
        format!("command failed (exit {code}): `{cmd}` | {}", tail.join(" / "))
    };

    CheckResult {
        name,
        status: "fail",
        detail,
        findings: vec![],
    }
}

pub fn run_all(
    spec_path: &Path,
    base: &str,
    cmd: Option<&str>,
    skip_diff: bool,
) -> (i32, Vec<CheckResult>) {
    let mut checks = Vec::new();
    checks.push(spec_check(spec_path));

    if skip_diff {
        checks.push(CheckResult {
            name: "diff-check".to_string(),
            status: "skipped",
            detail: "skipped via --skip-diff".to_string(),
            findings: vec![],
        });
    } else {
        checks.push(diff_check(base));
    }

    if let Some(c) = cmd {
        checks.push(run_cmd(c));
    }

    let exit_code = compute_exit_code(&checks);
    (exit_code, checks)
}

pub fn compute_exit_code(checks: &[CheckResult]) -> i32 {
    if checks.iter().any(|c| c.status == "error") {
        2
    } else if checks.iter().any(|c| c.status == "fail") {
        1
    } else {
        0
    }
}
