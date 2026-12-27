// Store only outcomes and elapsed milliseconds, never commands, prompts or test output.
use crate::json::{quote, CheckResult};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};
const HISTORY: &str = ".adlc/metrics.tsv";
fn agent() -> Option<String> {
    std::env::var_os("ADLC_AGENT").map(|value| {
        value
            .into_string()
            .ok()
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= 48
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            })
            .unwrap_or_else(|| "default".into())
    })
}
pub fn record(code: i32, ms: u128, checks: &[CheckResult]) -> Result<(), String> {
    let label = agent().unwrap_or_else(|| "default".into());
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let failed = checks
        .iter()
        .find(|c| matches!(c.status, "fail" | "error"))
        .map_or("none", |c| c.name.as_str());
    fs::create_dir_all(".adlc")
        .and_then(|_| {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(HISTORY)?
                .write_all(format!("{at}\t{code}\t{ms}\t{failed}\t{label}\n").as_bytes())
        })
        .map_err(|e| e.to_string())
}
pub fn report(json: bool) -> Result<(), String> {
    let raw = match fs::read_to_string(HISTORY) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let (mut runs, mut passed, mut errors, mut total) = (0u64, 0u64, 0u64, 0u128);
    let mut failures = std::collections::BTreeMap::new();
    let filter = agent();
    for row in raw.lines().rev() {
        if runs == 50 {
            break;
        }
        let fields: Vec<_> = row.split('\t').collect();
        let [_, code, ms, gate, label] = fields.as_slice() else {
            return Err("invalid metrics row".into());
        };
        if filter.as_deref().is_some_and(|f| f != *label) {
            continue;
        }
        total = total
            .checked_add(ms.parse().map_err(|_| "invalid duration")?)
            .ok_or("duration overflow")?;
        runs += 1;
        match *code {
            "0" => passed += 1,
            "1" => *failures.entry(*gate).or_insert(0) += 1,
            "2" => errors += 1,
            _ => return Err("invalid exit code".into()),
        }
    }
    let (gate, n) = failures
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .unwrap_or(("none", 0));
    let mean = total / u128::from(runs.max(1));
    let tip = if errors > 0 {
        "Resolve environment errors before adjusting the workflow."
    } else if n < 2 {
        "Collect more evidence before changing rules."
    } else if gate.starts_with("eval") {
        "Reproduce the recurring regression and review its research assumption."
    } else if gate == "research-check" {
        "Validate evidence links before planning."
    } else {
        "Move the recurring failing check earlier in the affected slice."
    };
    if json {
        println!("{{\"runs\":{runs},\"passed\":{passed},\"failed\":{},\"errors\":{errors},\"mean_ms\":{mean},\"top_failure\":{},\"count\":{n},\"recommendation\":{}}}",runs-passed-errors,quote(gate),quote(tip))
    } else {
        println!("{passed}/{runs} runs passed, {errors} environment errors, mean {mean} ms. Top failure: {gate} ({n}). {tip}")
    }
    Ok(())
}
