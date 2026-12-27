// Version-controlled golden cases. Never execute commands from evidence files.
use crate::json::CheckResult;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn id(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix).is_some_and(|n| {
        !n.starts_with('0') && n.parse::<u32>().is_ok() && n.bytes().all(|c| c.is_ascii_digit())
    })
}
fn source(s: &str) -> bool {
    if let Some(url) = s.strip_prefix("https://") {
        let host = url.split(['/', '?', '#']).next().unwrap_or("");
        return !url.chars().any(char::is_whitespace)
            && host.contains('.')
            && host.split('.').all(|part| {
                !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            });
    }
    let Ok(root) = fs::canonicalize(".") else {
        return false;
    };
    Path::new(s).is_relative()
        && fs::canonicalize(s).is_ok_and(|p| p.starts_with(root) && p.is_file())
}
fn criteria(spec: &str, errors: &mut Vec<String>) -> BTreeSet<String> {
    let mut active = false;
    let mut ids = BTreeSet::new();
    let mut fence: Option<(char, usize)> = None;
    for line in spec.lines().map(str::trim) {
        if let Some((ch, n)) = fence {
            if line.len() >= n && line.chars().all(|c| c == ch) {
                fence = None;
            }
            continue;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            let ch = line.chars().next().unwrap();
            fence = Some((ch, line.chars().take_while(|c| *c == ch).count()));
            continue;
        }
        if line.starts_with("## ") {
            active = line.eq_ignore_ascii_case("## Acceptance Criteria");
        }
        if active {
            if let Some(item) = ["- [ ] ", "- [x] ", "- [X] "]
                .iter()
                .find_map(|p| line.strip_prefix(p))
            {
                let mut words = item.split_whitespace();
                if let (Some(ac), Some(_)) = (words.next(), words.next()) {
                    if id(ac, "AC") && !ids.insert(ac.to_owned()) {
                        errors.push(format!("duplicate criterion {ac}"));
                    }
                }
            }
        }
    }
    ids
}
fn check(name: &str, ok: bool, detail: String) -> CheckResult {
    CheckResult {
        name: name.into(),
        status: if ok { "pass" } else { "fail" },
        detail,
        findings: vec![],
    }
}
fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub struct Baseline {
    cases: BTreeMap<String, (String, String)>,
    previous: Option<std::time::SystemTime>,
}

fn modified(path: &Path) -> Option<std::time::SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

pub fn prepare(
    spec: &Path,
    ledger: &Path,
    output: Option<&Path>,
    checks: &mut Vec<CheckResult>,
) -> Result<Option<Baseline>, String> {
    let spec = read(spec)?;
    let ledger = read(ledger)?;
    let mut errors = vec![];
    let ids = criteria(&spec, &mut errors);
    let mut cases = BTreeMap::new();
    for (i, row) in ledger.lines().enumerate() {
        if row.trim().is_empty() || row.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = row.split('\t').map(str::trim).collect();
        let problem = match fields.as_slice() {
            [r, ac, _, src, _, _, _, expected] => {
                if fields.iter().any(|v| {
                    v.is_empty()
                        || matches!(
                            v.to_ascii_lowercase().as_str(),
                            "pending" | "unknown" | "tbd" | "?"
                        )
                }) {
                    Some("missing or unresolved field")
                } else if !id(r, "R") || !id(ac, "AC") || !ids.contains(*ac) {
                    Some("invalid R ID or missing SPEC acceptance criterion")
                } else if !source(src) {
                    Some("expected HTTPS source or existing repo file")
                } else if cases
                    .insert(r.to_string(), (ac.to_string(), expected.to_string()))
                    .is_some()
                {
                    Some("duplicate research ID")
                } else {
                    None
                }
            }
            _ => Some("expected 8 tab-separated fields"),
        };
        if let Some(msg) = problem {
            errors.push(format!("line {}: {msg}", i + 1))
        }
    }
    if cases.is_empty() {
        errors.push("no research cases".into())
    }
    if !errors.is_empty() {
        checks.push(check("research-check", false, errors.join(", ")));
        return Ok(None);
    }
    checks.push(check(
        "research-check",
        true,
        format!("{} linked cases", cases.len()),
    ));
    Ok(Some(Baseline {
        cases,
        previous: output.and_then(modified),
    }))
}
pub fn observe(
    baseline: Baseline,
    path: &Path,
    checks: &mut Vec<CheckResult>,
) -> Result<(), String> {
    let cases = baseline.cases;
    if baseline.previous.is_some() && modified(path) == baseline.previous {
        checks.push(check(
            "eval",
            false,
            "command left observations unchanged, use a fresh output path".into(),
        ));
        return Ok(());
    }
    let raw = read(path)?;
    let mut seen = BTreeSet::new();
    for (i, row) in raw.lines().enumerate() {
        if row.trim().is_empty() || row.starts_with('#') {
            continue;
        }
        let Some((r, value)) = row.split_once('\t') else {
            checks.push(check(
                "eval",
                false,
                format!("malformed observation line {}", i + 1),
            ));
            continue;
        };
        if !cases.contains_key(r) || !seen.insert(r) {
            checks.push(check(
                "eval",
                false,
                format!("unknown or duplicate ID at line {}", i + 1),
            ));
            continue;
        }
        let (ac, expected) = &cases[r];
        let ok = value == expected;
        checks.push(check(
            &format!("eval-{r}"),
            ok,
            format!(
                "{ac} {}",
                if ok {
                    "matched"
                } else {
                    "regression against expected value"
                }
            ),
        ));
    }
    for r in cases.keys().filter(|r| !seen.contains(r.as_str())) {
        checks.push(check("eval", false, format!("missing observation for {r}")));
    }
    Ok(())
}
