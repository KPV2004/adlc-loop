// Harness-level RSI primitives for adlc-loop (zero external crates):
// - State file (.adlc/state.json) with retry budget & thrashing circuit breaker
// - Trace ledger (.adlc/traces.jsonl) for Stage 6 outer-loop analysis
// - Risk-based selective human gate classification (`adlc-gate risk`)
// - Lifecycle hooks: pre-tool, post-tool, session-start, stop

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::checks::find_diff_rule_matches;
use crate::graph::{parse_json, parse_nodes, JsonVal};
use crate::json::quote;
use crate::sha256::sha256_hex;

pub const DEFAULT_STATE_PATH: &str = ".adlc/state.json";
pub const DEFAULT_TRACE_PATH: &str = ".adlc/traces.jsonl";
pub const MAX_RETRIES: u32 = 3;
pub const THRASH_LIMIT: u32 = 2;

const SECRET_PATTERNS: &[(&str, &str)] = &[
    ("openai-key", "sk-"),
    ("github-pat", "ghp_"),
    ("github-oauth", "gho_"),
    ("aws-access-key", "AKIA"),
    ("private-key", "BEGIN PRIVATE KEY"),
    ("rsa-private-key", "BEGIN RSA PRIVATE KEY"),
    ("openssh-private-key", "BEGIN OPENSSH PRIVATE KEY"),
    ("ec-private-key", "BEGIN EC PRIVATE KEY"),
];

const SENSITIVE_PATHS: &[&str] = &[
    "constraints.md",
    ".env",
    "auth",
    "schema",
    "migration",
    "payment",
    "billing",
    "security",
];

#[derive(Clone, Debug)]
pub struct AdlcState {
    pub stage: u32,
    pub active_slice: String,
    pub retries: u32,
    pub last_gate_status: String,
    pub last_error_sig: String,
    pub same_sig_streak: u32,
    pub circuit_breaker: bool,
    pub stop_warned: bool,
}

impl Default for AdlcState {
    fn default() -> Self {
        Self {
            stage: 1,
            active_slice: String::new(),
            retries: 0,
            last_gate_status: "unknown".to_string(),
            last_error_sig: String::new(),
            same_sig_streak: 0,
            circuit_breaker: false,
            stop_warned: false,
        }
    }
}

impl AdlcState {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"stage\":{},\"active_slice\":{},\"retries\":{},\"max_retries\":{},\"last_gate_status\":{},\"last_error_sig\":{},\"same_sig_streak\":{},\"circuit_breaker\":{},\"stop_warned\":{}}}",
            self.stage,
            quote(&self.active_slice),
            self.retries,
            MAX_RETRIES,
            quote(&self.last_gate_status),
            quote(&self.last_error_sig),
            self.same_sig_streak,
            self.circuit_breaker,
            self.stop_warned,
        )
    }
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn get_obj_str(m: &BTreeMap<String, JsonVal>, key: &str) -> Option<String> {
    match m.get(key) {
        Some(JsonVal::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

fn get_obj_u32(m: &BTreeMap<String, JsonVal>, key: &str) -> Option<u32> {
    match m.get(key) {
        Some(JsonVal::Num(n)) if *n >= 0.0 && n.is_finite() => Some(*n as u32),
        _ => None,
    }
}

fn get_obj_bool(m: &BTreeMap<String, JsonVal>, key: &str) -> Option<bool> {
    // JsonVal::Bool is a unit variant; read raw field safely via parse_bool_field.
    match m.get(key) {
        Some(JsonVal::Bool) => Some(true),
        _ => None,
    }
}

fn parse_raw_bool(raw: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\":");
    let idx = raw.find(&needle)?;
    let rest = raw[idx + needle.len()..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub fn load_state(path: &Path) -> AdlcState {
    let Ok(raw) = fs::read_to_string(path) else {
        return AdlcState::default();
    };
    let Ok(JsonVal::Obj(m)) = parse_json(&raw) else {
        return AdlcState::default();
    };
    let mut s = AdlcState::default();
    if let Some(v) = get_obj_u32(&m, "stage") {
        s.stage = v;
    }
    if let Some(v) = get_obj_str(&m, "active_slice") {
        s.active_slice = v;
    }
    if let Some(v) = get_obj_u32(&m, "retries") {
        s.retries = v;
    }
    if let Some(v) = get_obj_str(&m, "last_gate_status") {
        s.last_gate_status = v;
    }
    if let Some(v) = get_obj_str(&m, "last_error_sig") {
        s.last_error_sig = v;
    }
    if let Some(v) = get_obj_u32(&m, "same_sig_streak") {
        s.same_sig_streak = v;
    }
    if let Some(v) = parse_raw_bool(&raw, "circuit_breaker") {
        s.circuit_breaker = v;
    } else if get_obj_bool(&m, "circuit_breaker").is_some() {
        s.circuit_breaker = true;
    }
    if let Some(v) = parse_raw_bool(&raw, "stop_warned") {
        s.stop_warned = v;
    }
    s
}

pub fn save_state(path: &Path, state: &AdlcState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
    }
    fs::write(path, format!("{}\n", state.to_json()))
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
}

pub fn error_signature(text: &str) -> String {
    let norm: String = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join("|");
    let digest = sha256_hex(norm.as_bytes());
    digest[..12].to_string()
}

pub fn append_trace(
    trace_path: &Path,
    cmd: &str,
    exit_code: i32,
    error_sig: &str,
    slice: &str,
) -> Result<(), String> {
    if let Some(parent) = trace_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(trace_path)
        .map_err(|e| format!("failed to open {}: {e}", trace_path.display()))?;
    let line = format!(
        "{{\"at\":{},\"cmd\":{},\"exit_code\":{},\"error_sig\":{},\"slice\":{}}}\n",
        now_unix_secs(),
        quote(cmd),
        exit_code,
        quote(error_sig),
        quote(slice),
    );
    file.write_all(line.as_bytes())
        .map_err(|e| format!("failed to append trace: {e}"))
}

/// Update state + retry/circuit-breaker + append trace on failure.
pub fn record_outcome(
    state_path: &Path,
    trace_path: &Path,
    cmd: &str,
    exit_code: i32,
    err_detail: &str,
) -> AdlcState {
    let mut state = load_state(state_path);
    if exit_code == 0 {
        state.last_gate_status = "pass".to_string();
        state.retries = 0;
        state.last_error_sig.clear();
        state.same_sig_streak = 0;
        state.circuit_breaker = false;
        state.stop_warned = false;
    } else {
        let sig = error_signature(err_detail);
        state.last_gate_status = if exit_code == 2 {
            "error".to_string()
        } else {
            "fail".to_string()
        };
        state.retries += 1;
        if state.last_error_sig == sig && !sig.is_empty() {
            state.same_sig_streak += 1;
        } else {
            state.last_error_sig = sig.clone();
            state.same_sig_streak = 1;
        }
        if state.retries >= MAX_RETRIES || state.same_sig_streak >= THRASH_LIMIT {
            state.circuit_breaker = true;
        }
        let _ = append_trace(trace_path, cmd, exit_code, &sig, &state.active_slice);
    }
    let _ = save_state(state_path, &state);
    state
}

pub fn format_state(state: &AdlcState, json_mode: bool) -> String {
    if json_mode {
        state.to_json()
    } else {
        let cb = if state.circuit_breaker {
            "TRIPPED (stop & revisit SPEC.md / PLAN.md)"
        } else {
            "ok"
        };
        let slice = if state.active_slice.is_empty() {
            "-"
        } else {
            &state.active_slice
        };
        format!(
            "Stage: {} | Slice: {} | Retries: {}/{} | Last gate: {} | Streak: {} | Circuit breaker: {}",
            state.stage,
            slice,
            state.retries,
            MAX_RETRIES,
            state.last_gate_status,
            state.same_sig_streak,
            cb
        )
    }
}

pub fn format_traces(trace_path: &Path, tail: usize, json_mode: bool) -> String {
    let raw = match fs::read_to_string(trace_path) {
        Ok(c) => c,
        Err(_) => {
            return if json_mode {
                "{\"ok\":true,\"total\":0,\"entries\":[],\"top_error_sigs\":[]}".to_string()
            } else {
                format!("No traces yet at {}", trace_path.display())
            };
        }
    };

    let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
    let total = lines.len();
    let mut sig_counts: BTreeMap<String, usize> = BTreeMap::new();
    for line in &lines {
        if let Ok(JsonVal::Obj(m)) = parse_json(line) {
            if let Some(sig) = get_obj_str(&m, "error_sig") {
                if !sig.is_empty() {
                    *sig_counts.entry(sig).or_insert(0) += 1;
                }
            }
        }
    }
    let mut top_sigs: Vec<(String, usize)> = sig_counts.into_iter().collect();
    top_sigs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_sigs.truncate(5);

    let start = total.saturating_sub(tail);
    let recent = &lines[start..];

    if json_mode {
        let sigs_json = top_sigs
            .iter()
            .map(|(s, c)| format!("{{\"error_sig\":{},\"count\":{c}}}", quote(s)))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"ok\":true,\"total\":{total},\"entries\":[{}],\"top_error_sigs\":[{sigs_json}]}}",
            recent.join(",")
        )
    } else {
        let mut out = vec![format!("Traces: {total} total (showing last {})", recent.len())];
        if !top_sigs.is_empty() {
            out.push("Recurring error signatures:".to_string());
            for (s, c) in &top_sigs {
                out.push(format!("  - {s}: {c}x"));
            }
        }
        out.push("Recent entries:".to_string());
        for l in recent {
            out.push(format!("  {l}"));
        }
        out.join("\n")
    }
}

pub fn read_stdin_if_piped() -> String {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    buf
}

fn is_sensitive_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    SENSITIVE_PATHS.iter().any(|p| lower.contains(p))
}

fn is_low_risk_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md")
        || lower.ends_with(".txt")
        || lower.contains("/tests/")
        || lower.contains(".test.")
        || lower.contains(".spec.")
        || lower.starts_with("tests/")
}

fn scan_content_for_blocks(content: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    for line in content.lines() {
        for pat in find_diff_rule_matches(line) {
            reasons.push(format!("disallowed suppression/skip pattern `{pat}`"));
        }
        for (label, needle) in SECRET_PATTERNS {
            if line.contains(needle) {
                reasons.push(format!("potential secret detected (`{label}`)"));
            }
        }
    }
    reasons.sort();
    reasons.dedup();
    reasons
}

pub fn hook_pre_tool(
    file_opt: Option<&str>,
    content_opt: Option<&str>,
    spec_path: &Path,
    stdin_payload: &str,
) -> (i32, String) {
    let mut file = file_opt.unwrap_or("").to_string();
    let mut content = content_opt.unwrap_or("").to_string();

    if (file.is_empty() || content.is_empty()) && !stdin_payload.trim().is_empty() {
        if let Ok(JsonVal::Obj(root)) = parse_json(stdin_payload) {
            let input_map = match root
                .get("tool_input")
                .or_else(|| root.get("tool_args"))
                .or_else(|| root.get("args"))
            {
                Some(JsonVal::Obj(m)) => Some(m),
                _ => Some(&root),
            };
            if let Some(m) = input_map {
                if file.is_empty() {
                    file = get_obj_str(m, "file_path")
                        .or_else(|| get_obj_str(m, "path"))
                        .or_else(|| get_obj_str(m, "Path"))
                        .unwrap_or_default();
                }
                if content.is_empty() {
                    let mut collected = get_obj_str(m, "content")
                        .or_else(|| get_obj_str(m, "Content"))
                        .or_else(|| get_obj_str(m, "new_string"))
                        .or_else(|| get_obj_str(m, "Replacement"))
                        .unwrap_or_default();
                    if collected.is_empty() {
                        if let Some(JsonVal::Arr(edits)) = m.get("Edits") {
                            let mut parts = Vec::new();
                            for item in edits {
                                if let JsonVal::Obj(em) = item {
                                    if let Some(r) = get_obj_str(em, "Replacement") {
                                        parts.push(r);
                                    }
                                }
                            }
                            collected = parts.join("\n");
                        }
                    }
                    content = collected;
                }
            }
        }
    }

    let mut blocks = Vec::new();
    if !file.is_empty() && is_sensitive_path(&file) && !spec_path.is_file() {
        blocks.push(format!(
            "blocked edit to sensitive path `{file}` without {}",
            spec_path.display()
        ));
    }
    if !content.is_empty() {
        blocks.extend(scan_content_for_blocks(&content));
    }

    if !blocks.is_empty() {
        // Exit code 2 signals block in standard agent PreToolUse hooks.
        (2, format!("adlc-gate pre-tool blocked: {}", blocks.join("; ")))
    } else {
        (0, String::new())
    }
}

pub fn hook_post_tool(
    state_path: &Path,
    trace_path: &Path,
    cmd_opt: Option<&str>,
    exit_code_opt: Option<i32>,
    err_opt: Option<&str>,
    stdin_payload: &str,
) -> (i32, String) {
    let mut cmd = cmd_opt.unwrap_or("").to_string();
    let mut exit_code = exit_code_opt;
    let mut err_text = err_opt.unwrap_or("").to_string();

    if !stdin_payload.trim().is_empty() {
        if let Ok(JsonVal::Obj(root)) = parse_json(stdin_payload) {
            if cmd.is_empty() {
                if let Some(JsonVal::Obj(ti)) = root
                    .get("tool_input")
                    .or_else(|| root.get("tool_args"))
                    .or_else(|| root.get("args"))
                {
                    cmd = get_obj_str(ti, "command")
                        .or_else(|| get_obj_str(ti, "CommandLine"))
                        .or_else(|| get_obj_str(ti, "cmd"))
                        .unwrap_or_default();
                } else {
                    cmd = get_obj_str(&root, "cmd")
                        .or_else(|| get_obj_str(&root, "command"))
                        .or_else(|| get_obj_str(&root, "CommandLine"))
                        .unwrap_or_default();
                }
            }
            if exit_code.is_none() {
                if let Some(JsonVal::Obj(tr)) = root
                    .get("tool_response")
                    .or_else(|| root.get("tool_result"))
                    .or_else(|| root.get("result"))
                {
                    exit_code = get_obj_u32(tr, "exit_code")
                        .or_else(|| get_obj_u32(tr, "exitCode"))
                        .map(|v| v as i32);
                    if err_text.is_empty() {
                        err_text = get_obj_str(tr, "stderr")
                            .or_else(|| get_obj_str(tr, "output"))
                            .unwrap_or_default();
                    }
                } else {
                    exit_code = get_obj_u32(&root, "exit_code")
                        .or_else(|| get_obj_u32(&root, "exitCode"))
                        .map(|v| v as i32);
                }
            }
        }
    }

    let code = exit_code.unwrap_or(0);
    if code == 0 {
        return (0, String::new());
    }
    if cmd.is_empty() {
        cmd = "tool".to_string();
    }
    let state = record_outcome(state_path, trace_path, &cmd, code, &err_text);
    let msg = if state.circuit_breaker {
        format!(
            "adlc-gate circuit breaker TRIPPED (retries={}/{}, streak={}, sig={}): stop patching and revisit SPEC.md / PLAN.md",
            state.retries, MAX_RETRIES, state.same_sig_streak, state.last_error_sig
        )
    } else {
        format!(
            "adlc-gate trace recorded (retries={}/{}, streak={}, sig={})",
            state.retries, MAX_RETRIES, state.same_sig_streak, state.last_error_sig
        )
    };
    (0, msg)
}

pub fn hook_session_start(state_path: &Path) -> String {
    if !state_path.is_file() {
        return "adlc-loop: no active .adlc/state.json (run `adlc-gate state set --stage 1` or `adlc-gate spec-check` to begin).".to_string();
    }
    let state = load_state(state_path);
    format!("adlc-loop resume: {}", format_state(&state, false))
}

pub fn hook_stop(state_path: &Path) -> (i32, String) {
    let mut state = load_state(state_path);
    let out = Command::new("git")
        .args(["diff", "--name-only", "HEAD"])
        .output();
    let dirty = out
        .ok()
        .filter(|o| o.status.success())
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);

    if dirty && state.last_gate_status != "pass" && !state.stop_warned {
        state.stop_warned = true;
        let _ = save_state(state_path, &state);
        return (
            0,
            "adlc-loop warning: uncommitted git diff exists and last_gate_status is not `pass`. Run `adlc-gate run` before finishing.".to_string(),
        );
    }
    (0, String::new())
}

pub fn risk_check(base: &str, cache_path: &Path, json_mode: bool) -> (i32, String) {
    let output = match Command::new("git")
        .args(["diff", "--name-only", base])
        .output()
    {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            return (2, format!("git diff --name-only {base} failed: {err}"));
        }
        Err(e) => return (2, format!("failed to run git diff: {e}")),
    };

    let files: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    let backlink_map: BTreeMap<String, usize> = fs::read_to_string(cache_path)
        .ok()
        .and_then(|raw| parse_nodes(&raw).ok())
        .map(|nodes| {
            nodes
                .into_iter()
                .map(|n| (n.rel_path, n.backlinks.len()))
                .collect()
        })
        .unwrap_or_default();

    let mut high_reasons = Vec::new();
    let mut items_json = Vec::new();
    for f in &files {
        let backlinks = *backlink_map.get(f).unwrap_or(&0);
        let sensitive = is_sensitive_path(f);
        let low_file = is_low_risk_file(f);
        let level = if sensitive || (!low_file && backlinks >= 3) {
            let mut why = Vec::new();
            if sensitive {
                why.push("sensitive-path");
            }
            if !low_file && backlinks >= 3 {
                why.push("core-hub");
            }
            high_reasons.push(format!("{f} ({}, backlinks={backlinks})", why.join("+")));
            "high"
        } else {
            "low"
        };
        items_json.push(format!(
            "{{\"file\":{},\"risk\":{},\"backlinks\":{backlinks}}}",
            quote(f),
            quote(level)
        ));
    }

    let overall = if high_reasons.is_empty() { "low" } else { "high" };
    let require_human = !high_reasons.is_empty();
    let out = if json_mode {
        format!(
            "{{\"ok\":true,\"risk\":{},\"require_human_approval\":{},\"changed_files\":[{}],\"high_risk_reasons\":[{}]}}",
            quote(overall),
            require_human,
            items_json.join(","),
            high_reasons
                .iter()
                .map(|s| quote(s))
                .collect::<Vec<_>>()
                .join(",")
        )
    } else if high_reasons.is_empty() {
        format!("Risk: LOW ({} changed file(s)) — eligible for streamlined approval", files.len())
    } else {
        format!(
            "Risk: HIGH — human approval REQUIRED:\n{}",
            high_reasons
                .iter()
                .map(|r| format!("  - {r}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    (0, out)
}

fn is_ui_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".tsx")
        || lower.ends_with(".jsx")
        || lower.ends_with(".vue")
        || lower.ends_with(".svelte")
        || lower.ends_with(".css")
        || lower.ends_with(".scss")
        || lower.ends_with(".html")
}

/// Deterministic subagent vs inline dispatcher for the main Orchestrator.
pub fn dispatch_plan(
    base: &str,
    cache_path: &Path,
    files_override: Option<usize>,
    slices: usize,
    force_ui: bool,
    risk_override: Option<&str>,
    json_mode: bool,
) -> (i32, String) {
    let changed_files: Vec<String> = if files_override.is_some() {
        Vec::new()
    } else {
        Command::new("git")
            .args(["diff", "--name-only", base])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    };

    let file_count = files_override.unwrap_or(changed_files.len());
    let has_cache = cache_path.is_file();
    let touches_ui = force_ui || changed_files.iter().any(|f| is_ui_file(f));

    let backlink_map: BTreeMap<String, usize> = fs::read_to_string(cache_path)
        .ok()
        .and_then(|raw| parse_nodes(&raw).ok())
        .map(|nodes| {
            nodes
                .into_iter()
                .map(|n| (n.rel_path, n.backlinks.len()))
                .collect()
        })
        .unwrap_or_default();

    let high_risk = match risk_override {
        Some("high") => true,
        Some("low") => false,
        _ => changed_files.iter().any(|f| {
            let backlinks = *backlink_map.get(f).unwrap_or(&0);
            is_sensitive_path(f) || (!is_low_risk_file(f) && backlinks >= 3)
        }),
    };

    let mut subagents: Vec<(&str, &str)> = Vec::new();
    if !has_cache || file_count > 5 {
        subagents.push(("researcher", "code graph missing or >5 files touched"));
    }
    if slices >= 2 || file_count > 3 {
        subagents.push(("implementer", "multiple slices or >3 files (use isolated worktree)"));
    }
    if touches_ui {
        subagents.push(("ui-verifier", "frontend/UI files changed (before/after + ui-journey-review)"));
    }
    if high_risk || file_count >= 3 {
        subagents.push(("reviewer", "high-risk change or >=3 files (fresh-context diff review)"));
    }

    let mode = if subagents.is_empty() {
        "inline"
    } else {
        "subagents"
    };

    let out = if json_mode {
        let items = subagents
            .iter()
            .map(|(role, reason)| {
                format!(
                    "{{\"role\":{},\"reason\":{}}}",
                    quote(role),
                    quote(reason)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"ok\":true,\"mode\":{},\"file_count\":{},\"slices\":{},\"touches_ui\":{},\"high_risk\":{},\"has_code_graph\":{},\"spawn\":[{}]}}",
            quote(mode),
            file_count,
            slices,
            touches_ui,
            high_risk,
            has_cache,
            items
        )
    } else if subagents.is_empty() {
        format!(
            "Dispatch: INLINE (files={file_count}, slices={slices}, ui={touches_ui}, high_risk={high_risk}) — handle directly in main agent."
        )
    } else {
        let mut lines = vec![format!(
            "Dispatch: SUBAGENTS (files={file_count}, slices={slices}, ui={touches_ui}, high_risk={high_risk})"
        )];
        for (role, reason) in &subagents {
            lines.push(format!("  - spawn `{role}`: {reason}"));
        }
        lines.join("\n")
    };

    (0, out)
}

/// The host orchestrator executes this plan. No agents or network requests run in the CLI.
pub fn research_dispatch(depth: &str, json_mode: bool) -> Result<String, String> {
    let task = match depth {
        "local" => "Check nearby code, tests and wiki notes for established behavior.",
        "focused" => "Resolve one uncertainty using a version-matched primary source or a reproduction.",
        "deep" => "Give all researchers the same decision question, constraints and project context.",
        _ => return Err("expected --research local, focused or deep".into()),
    };
    let jobs: &[(&str, &str)] = if depth == "deep" {
        &[
            ("product", "Identify the affected user, evidence of need and a measurable success criterion."),
            ("technical", "Check current code and pinned dependencies against primary docs. Propose a reproduction."),
            ("architecture", "Compare viable designs and the status quo on cost, compatibility, risk and rollback."),
        ]
    } else {
        &[]
    };
    let parallel = !jobs.is_empty();
    let mode = if parallel { "subagents" } else { "inline" };
    let contract = "Return findings with source path or URL, version/date, counterevidence, unknowns and a falsifiable check.";
    let synthesis = "Orchestrator only: reconcile findings, flag unresolved conflicts and link each decision to a criterion and test.";
    if json_mode {
        let spawn = jobs
            .iter()
            .map(|(role, goal)| {
                format!(
                    r#"{{"role":{},"read_only":true,"goal":{}}}"#,
                    quote(role),
                    quote(goal)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!(
            r#"{{"ok":true,"depth":{},"mode":{},"parallel":{parallel},"task":{},"spawn":[{spawn}],"contract":{},"synthesis":{}}}"#,
            quote(depth), quote(mode), quote(task), quote(contract), quote(synthesis)
        ))
    } else {
        let mut lines = vec![format!("Research {depth} ({mode}, parallel={parallel}) — {task}")];
        for (role, goal) in jobs {
            lines.push(format!("  - {role} (read-only) — {goal}"));
        }
        lines.push(contract.into());
        lines.push(synthesis.into());
        Ok(lines.join("\n"))
    }
}
