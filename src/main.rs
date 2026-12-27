mod checks;
mod dashboard;
mod evidence;
mod graph;
mod indexer;
mod json;
mod lessons;
mod metrics;
mod rsi;
mod sha256;
mod tools;
mod ui_journey;

use std::env;
use std::path::PathBuf;
use std::process;

use checks::{compute_exit_code, diff_check, run_all, spec_check};
use dashboard::build_dashboard;
use graph::{extract_subgraph, format_subgraph, format_summary, load_or_build_graph, parse_nodes};
use json::{report_json, CheckResult};
use rsi::{
    dispatch_plan, format_state, format_traces, hook_post_tool, hook_pre_tool, hook_session_start,
    hook_stop, load_state, read_stdin_if_piped, record_outcome, risk_check, save_state,
    DEFAULT_STATE_PATH, DEFAULT_TRACE_PATH,
};
use tools::{blast_radius, doctor_statuses, format_doctor, security_check};
use ui_journey::{build_site, format_inspect, validate_journey};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "\
adlc-gate {VERSION}
Deterministic gate and tool-wrapper core for the adlc-loop orchestrator skill.

USAGE:
  adlc-gate run [--research PATH --actual PATH] [--spec PATH] [--base REF] [--cmd CMD] [--skip-diff] [--no-state] [--json]
  adlc-gate memory --query TEXT [--budget N] [--ollama] [--json]
  adlc-gate orchestrate [status|run] [--plan PATH] [--worker PATH] [--jobs N] [--json]
  adlc-gate optimize <compare|apply|rollback> [options]
  adlc-gate monitor --source EVENTS.jsonl [--threshold N] [--recover N] [--watch N] [--json]
  adlc-gate observe [--import EVENTS.jsonl|--codex-current|--agent-stdin] [--prices PRICES.json] [--json]
  adlc-gate research --question TEXT [--compare MATRIX.json] --source FILE_OR_HTTPS [--source ...] [--offline] [--json]
  adlc-gate research --audit-wiki DIR [--json]
  adlc-gate panel --model LOCAL_MODEL [--port N] [--judge] [--json] < report.json
  adlc-gate benchmark --cases FILE --before CMD --after CMD [--judge CMD] [--json]
  adlc-gate research-check [--research PATH] [--spec PATH] [--json]
  adlc-gate eval --actual PATH [--research PATH] [--spec PATH] [--json]
  adlc-gate dispatch --research local|focused|deep [--json]
  adlc-gate lessons --query TERM [--wiki DIR] [--json]
  adlc-gate metrics [--json]
  adlc-gate spec-check [--spec PATH] [--json]
  adlc-gate diff-check [--base REF] [--json]
  adlc-gate blast-radius [--repo PATH] [--limit N] [--json]
  adlc-gate context [--repo PATH] [--limit N] [--file REL_PATH] [--depth N] [--cache PATH] [--refresh] [--json]
  adlc-gate ui-journey inspect <FILE...> [--json]
  adlc-gate ui-journey validate <JOURNEY_JSON> [--json]
  adlc-gate ui-journey build <JOURNEY_JSON> --output <DIR> [--runtime-dir <DIR>] [--json]
  adlc-gate security [--base REF] [--json]
  adlc-gate risk [--base REF] [--cache PATH] [--json]
  adlc-gate dispatch [--base REF] [--cache PATH] [--files N] [--slices N] [--ui] [--risk low|high] [--json]
  adlc-gate state [show|set] [--stage N] [--slice ID] [--retries N] [--reset-retries] [--status S] [--json]
  adlc-gate trace [--file PATH] [--tail N] [--json]
  adlc-gate dashboard [--output DIR] [--state PATH] [--trace PATH] [--cache PATH] [--json]
  adlc-gate hook <pre-tool|post-tool|session-start|stop> [options]
  adlc-gate doctor [--json]

EXIT CODES:
  0  Pass (or explicitly skipped optional tool)
  1  Gate failure
  2  Usage or environment error"
    );
}

fn print_checks(checks: &[CheckResult], exit_code: i32, json_mode: bool) {
    let ok = exit_code == 0;
    if json_mode {
        println!("{}", report_json(ok, exit_code, checks));
        return;
    }

    for c in checks {
        let tag = match c.status {
            "pass" => "PASS",
            "fail" => "FAIL",
            "skipped" => "SKIP",
            _ => "ERR ",
        };
        println!("[{tag}] {}: {}", c.name, c.detail);
        for f in &c.findings {
            if f.line > 0 {
                println!("       {}:{} [{}] {}", f.file, f.line, f.pattern, f.text);
            } else {
                println!("       {} [{}] {}", f.file, f.pattern, f.text);
            }
        }
    }
}

fn next_arg(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn run_cli() -> Result<i32, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(sub) = args.first().map(String::as_str) else {
        print_help();
        return Ok(2);
    };

    match sub {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(0)
        }
        "-V" | "--version" => {
            println!("adlc-gate {VERSION}");
            Ok(0)
        }
        "spec-check" => {
            let mut spec = PathBuf::from("SPEC.md");
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--spec" => spec = PathBuf::from(next_arg(&args, &mut i, "--spec")?),
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for spec-check: {other}")),
                }
                i += 1;
            }
            let res = spec_check(&spec);
            let checks = [res];
            let code = compute_exit_code(&checks);
            print_checks(&checks, code, json_mode);
            Ok(code)
        }
        "diff-check" => {
            let mut base = "HEAD".to_string();
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--base" => base = next_arg(&args, &mut i, "--base")?,
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for diff-check: {other}")),
                }
                i += 1;
            }
            let res = diff_check(&base);
            let checks = [res];
            let code = compute_exit_code(&checks);
            print_checks(&checks, code, json_mode);
            Ok(code)
        }
        "research" | "benchmark" | "panel" | "observe" | "monitor" | "memory" | "orchestrate" | "optimize" => {
            let script = match sub {
                "research" => include_str!("../skill/adlc-loop/scripts/research.py"),
                "monitor" => include_str!("../skill/adlc-loop/scripts/monitor.py"),
                "observe" => include_str!("../skill/adlc-loop/scripts/observe.py"),
                "memory" => include_str!("../skill/adlc-loop/scripts/memory.py"),
                "orchestrate" => include_str!("../skill/adlc-loop/scripts/orchestrate.py"),
                "optimize" => include_str!("../skill/adlc-loop/scripts/optimize.py"),
                "panel" => include_str!("../skill/adlc-loop/scripts/panel.py"),
                _ => include_str!("../skill/adlc-loop/scripts/benchmark.py"),
            };
            let mut python = process::Command::new("python3");
            if sub == "panel" {
                python.env("ADLC_RESEARCH_PLAN", rsi::research_dispatch("deep", true)?);
            }
            let status = python.args(["-I", "-c", script]).args(&args[1..]).status()
                .map_err(|e| format!("{sub} requires Python 3: {e}"))?;
            Ok(status.code().unwrap_or(2))
        }
        "lessons" => lessons::cli(&args[1..]),
        "metrics" => {
            if args[1..].iter().any(|a| a != "--json") {
                return Err("expected metrics [--json]".into());
            }
            metrics::report(args.len() > 1)?;
            Ok(0)
        }
        "run" | "research-check" | "eval" => {
            let started = std::time::Instant::now();
            let mut research = None;
            let mut actual = None;
            let mut spec = PathBuf::from("SPEC.md");
            let mut base = "HEAD".to_string();
            let mut cmd: Option<String> = None;
            let mut skip_diff = false;
            let mut no_state = false;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--spec" => spec = PathBuf::from(next_arg(&args, &mut i, "--spec")?),
                    "--base" if sub == "run" => base = next_arg(&args, &mut i, "--base")?,
                    "--research" => {
                        research = Some(PathBuf::from(next_arg(&args, &mut i, "--research")?))
                    }
                    "--actual" if sub != "research-check" => {
                        actual = Some(PathBuf::from(next_arg(&args, &mut i, "--actual")?))
                    }
                    "--cmd" if sub == "run" => cmd = Some(next_arg(&args, &mut i, "--cmd")?),
                    "--skip-diff" if sub == "run" => skip_diff = true,
                    "--no-state" if sub == "run" => no_state = true,
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for {sub}: {other}")),
                }
                i += 1;
            }

            if (sub == "eval" || (sub == "run" && research.is_some())) && actual.is_none() {
                return Err("provide --actual PATH for evaluation".into());
            }
            let with_evidence = sub != "run" || actual.is_some();
            let mut checks = if sub == "run" {
                run_all(
                    &spec,
                    &base,
                    if with_evidence { None } else { cmd.as_deref() },
                    skip_diff,
                )
                .1
            } else {
                vec![spec_check(&spec)]
            };
            if with_evidence {
                let ledger = research.unwrap_or_else(|| PathBuf::from("RESEARCH.tsv"));
                let output = actual.as_deref().filter(|_| cmd.is_some());
                let result =
                    evidence::prepare(&spec, &ledger, output, &mut checks).and_then(|baseline| {
                        if let (Some(baseline), Some(path)) = (baseline, actual.as_deref()) {
                            if let Some(command) = cmd.as_deref() {
                                if compute_exit_code(&checks) != 0 {
                                    return Ok(());
                                }
                                checks.push(checks::run_cmd(command));
                                if compute_exit_code(&checks) != 0 {
                                    return Ok(());
                                }
                            }
                            evidence::observe(baseline, path, &mut checks)?;
                        }
                        Ok(())
                    });
                if let Err(detail) = result {
                    checks.push(CheckResult {
                        name: "evidence".into(),
                        status: "error",
                        detail,
                        findings: vec![],
                    });
                }
            }
            let code = compute_exit_code(&checks);
            if sub != "run" {
                print_checks(&checks, code, json_mode);
                return Ok(code);
            }
            if !no_state {
                if let Err(err) = metrics::record(code, started.elapsed().as_millis(), &checks) {
                    eprintln!("warning: metrics unavailable: {err}");
                }
                if env::var("ADLC_CAPTURE_USAGE").as_deref() == Ok("codex") {
                    let mut capture = process::Command::new("python3");
                    capture.args(["-I", "-c", include_str!("../skill/adlc-loop/scripts/observe.py"), "--codex-current"]);
                    if let Some(prices) = env::var_os("ADLC_PRICES") {
                        capture.arg("--prices").arg(prices);
                    }
                    if !capture.stdout(process::Stdio::null()).status().is_ok_and(|s| s.success()) {
                        eprintln!("warning: could not refresh Codex usage, use observe --codex-current for details");
                    }
                }
                let err_detail: String = checks
                    .iter()
                    .filter(|c| c.status == "fail" || c.status == "error")
                    .map(|c| format!("{}: {}", c.name, c.detail))
                    .collect::<Vec<_>>()
                    .join("\n");
                let label = cmd
                    .as_deref()
                    .map(|c| format!("adlc-gate run --cmd {c}"))
                    .unwrap_or_else(|| "adlc-gate run".to_string());
                let st = record_outcome(
                    &PathBuf::from(DEFAULT_STATE_PATH),
                    &PathBuf::from(DEFAULT_TRACE_PATH),
                    &label,
                    code,
                    &err_detail,
                );
                if st.circuit_breaker && !json_mode {
                    eprintln!(
                        "[CIRCUIT BREAKER] retries={}/{} streak={} sig={}: stop patching and revisit SPEC.md / PLAN.md",
                        st.retries,
                        rsi::MAX_RETRIES,
                        st.same_sig_streak,
                        st.last_error_sig
                    );
                }
            }
            print_checks(&checks, code, json_mode);
            Ok(code)
        }
        "blast-radius" => {
            let mut repo = PathBuf::from(".");
            let mut limit: u32 = 180;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_arg(&args, &mut i, "--repo")?),
                    "--limit" => {
                        let raw = next_arg(&args, &mut i, "--limit")?;
                        limit = raw
                            .parse::<u32>()
                            .map_err(|_| format!("invalid --limit value: {raw}"))?;
                    }
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for blast-radius: {other}")),
                }
                i += 1;
            }
            let (code, stdout, stderr) = blast_radius(&repo, limit);
            if code == 0 {
                print!("{stdout}");
                Ok(0)
            } else if json_mode {
                let msg = if !stderr.trim().is_empty() {
                    stderr.trim()
                } else {
                    "blast-radius failed"
                };
                println!(
                    "{{\"ok\":false,\"exit_code\":{},\"error\":{}}}",
                    code,
                    json::quote(msg)
                );
                Ok(code)
            } else {
                eprintln!("{}", stderr.trim());
                Ok(code)
            }
        }
        "context" => {
            let mut repo = PathBuf::from(".");
            let mut limit: u32 = 180;
            let mut file: Option<String> = None;
            let mut depth: usize = 1;
            let mut cache = PathBuf::from(".adlc/code-graph.json");
            let mut refresh = false;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => repo = PathBuf::from(next_arg(&args, &mut i, "--repo")?),
                    "--limit" => {
                        let raw = next_arg(&args, &mut i, "--limit")?;
                        limit = raw
                            .parse::<u32>()
                            .map_err(|_| format!("invalid --limit value: {raw}"))?;
                    }
                    "--file" => file = Some(next_arg(&args, &mut i, "--file")?),
                    "--depth" => {
                        let raw = next_arg(&args, &mut i, "--depth")?;
                        depth = raw
                            .parse::<usize>()
                            .map_err(|_| format!("invalid --depth value: {raw}"))?;
                    }
                    "--cache" => cache = PathBuf::from(next_arg(&args, &mut i, "--cache")?),
                    "--refresh" => refresh = true,
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for context: {other}")),
                }
                i += 1;
            }
            let (raw, cache_hit) = match load_or_build_graph(&repo, limit, &cache, refresh) {
                Ok(pair) => pair,
                Err((code, msg)) => {
                    if json_mode {
                        println!(
                            "{{\"ok\":false,\"exit_code\":{},\"error\":{}}}",
                            code,
                            json::quote(&msg)
                        );
                    } else {
                        eprintln!("error: {msg}");
                    }
                    return Ok(code);
                }
            };
            let nodes = match parse_nodes(&raw) {
                Ok(n) => n,
                Err(msg) => {
                    if json_mode {
                        println!("{{\"ok\":false,\"exit_code\":2,\"error\":{}}}", json::quote(&msg));
                    } else {
                        eprintln!("error: {msg}");
                    }
                    return Ok(2);
                }
            };
            match file {
                Some(target) => match extract_subgraph(&nodes, &target, depth) {
                    Some(subset) => {
                        println!(
                            "{}",
                            format_subgraph(&target, &cache, cache_hit, depth, &subset, json_mode)
                        );
                        Ok(0)
                    }
                    None => {
                        let msg = format!("node not found in code graph: {target}");
                        if json_mode {
                            println!(
                                "{{\"ok\":false,\"exit_code\":1,\"error\":{}}}",
                                json::quote(&msg)
                            );
                        } else {
                            eprintln!("error: {msg}");
                        }
                        Ok(1)
                    }
                },
                None => {
                    println!("{}", format_summary(&cache, cache_hit, &nodes, json_mode));
                    Ok(0)
                }
            }
        }
        "ui-journey" => {
            let Some(action) = args.get(1).map(String::as_str) else {
                return Err("ui-journey requires subcommand: inspect | validate | build".to_string());
            };
            match action {
                "inspect" => {
                    let mut paths = Vec::new();
                    let mut json_mode = false;
                    for arg in args.iter().skip(2) {
                        if arg == "--json" {
                            json_mode = true;
                        } else if arg.starts_with('-') {
                            return Err(format!("unknown flag for ui-journey inspect: {arg}"));
                        } else {
                            paths.push(PathBuf::from(arg));
                        }
                    }
                    if paths.is_empty() {
                        return Err("ui-journey inspect requires at least one image path".to_string());
                    }
                    let (code, output) = format_inspect(&paths, json_mode);
                    println!("{output}");
                    Ok(code)
                }
                "validate" => {
                    let mut path: Option<PathBuf> = None;
                    let mut json_mode = false;
                    for arg in args.iter().skip(2) {
                        if arg == "--json" {
                            json_mode = true;
                        } else if arg.starts_with('-') {
                            return Err(format!("unknown flag for ui-journey validate: {arg}"));
                        } else if path.is_none() {
                            path = Some(PathBuf::from(arg));
                        } else {
                            return Err(format!("unexpected extra argument: {arg}"));
                        }
                    }
                    let Some(jpath) = path else {
                        return Err("ui-journey validate requires a journey.json path".to_string());
                    };
                    match validate_journey(&jpath) {
                        Ok(v) => {
                            if json_mode {
                                println!(
                                    "{{\"ok\":true,\"title\":{},\"nodes\":{},\"screens\":{},\"assets\":{}}}",
                                    json::quote(&v.title),
                                    v.node_count,
                                    v.screen_count,
                                    v.asset_files.len()
                                );
                            } else {
                                println!(
                                    "[PASS] ui-journey validate: `{}` ({} nodes, {} screens, {} assets)",
                                    v.title,
                                    v.node_count,
                                    v.screen_count,
                                    v.asset_files.len()
                                );
                            }
                            Ok(0)
                        }
                        Err(msg) => {
                            if json_mode {
                                println!("{{\"ok\":false,\"error\":{}}}", json::quote(&msg));
                            } else {
                                eprintln!("[FAIL] ui-journey validate: {msg}");
                            }
                            Ok(1)
                        }
                    }
                }
                "build" => {
                    let mut path: Option<PathBuf> = None;
                    let mut output_dir: Option<PathBuf> = None;
                    let mut runtime_dir: Option<PathBuf> = None;
                    let mut json_mode = false;
                    let mut i = 2;
                    while i < args.len() {
                        match args[i].as_str() {
                            "--output" => output_dir = Some(PathBuf::from(next_arg(&args, &mut i, "--output")?)),
                            "--runtime-dir" => runtime_dir = Some(PathBuf::from(next_arg(&args, &mut i, "--runtime-dir")?)),
                            "--json" => json_mode = true,
                            other if other.starts_with('-') => {
                                return Err(format!("unknown flag for ui-journey build: {other}"));
                            }
                            other => {
                                if path.is_none() {
                                    path = Some(PathBuf::from(other));
                                } else {
                                    return Err(format!("unexpected extra argument: {other}"));
                                }
                            }
                        }
                        i += 1;
                    }
                    let Some(jpath) = path else {
                        return Err("ui-journey build requires a journey.json path".to_string());
                    };
                    let Some(out_dir) = output_dir else {
                        return Err("ui-journey build requires --output <dir>".to_string());
                    };
                    match build_site(&jpath, &out_dir, runtime_dir.as_deref()) {
                        Ok((nodes, screens)) => {
                            if json_mode {
                                println!(
                                    "{{\"ok\":true,\"output\":{},\"nodes\":{},\"screens\":{}}}",
                                    json::quote(&out_dir.display().to_string()),
                                    nodes,
                                    screens
                                );
                            } else {
                                println!(
                                    "[PASS] built ui-journey site at {} ({nodes} nodes, {screens} screens)",
                                    out_dir.display()
                                );
                            }
                            Ok(0)
                        }
                        Err(msg) => {
                            if json_mode {
                                println!("{{\"ok\":false,\"error\":{}}}", json::quote(&msg));
                            } else {
                                eprintln!("[FAIL] ui-journey build: {msg}");
                            }
                            Ok(1)
                        }
                    }
                }
                other => Err(format!("unknown ui-journey subcommand: {other} (expected inspect|validate|build)")),
            }
        }
        "security" => {
            let mut base = "origin/main".to_string();
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--base" => base = next_arg(&args, &mut i, "--base")?,
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for security: {other}")),
                }
                i += 1;
            }
            let (code, res) = security_check(&base);
            print_checks(&[res], code, json_mode);
            Ok(code)
        }
        "risk" => {
            let mut base = "HEAD".to_string();
            let mut cache = PathBuf::from(".adlc/code-graph.json");
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--base" => base = next_arg(&args, &mut i, "--base")?,
                    "--cache" => cache = PathBuf::from(next_arg(&args, &mut i, "--cache")?),
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for risk: {other}")),
                }
                i += 1;
            }
            let (code, out) = risk_check(&base, &cache, json_mode);
            if code == 0 {
                println!("{out}");
            } else {
                eprintln!("error: {out}");
            }
            Ok(code)
        }
        "dispatch" if args[1..].iter().any(|arg| arg == "--research") => {
            let mut depth = None;
            let mut json = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--research" if depth.is_none() => {
                        depth = Some(next_arg(&args, &mut i, "--research")?)
                    }
                    "--json" => json = true,
                    flag => return Err(format!("unexpected research dispatch flag: {flag}")),
                }
                i += 1;
            }
            println!(
                "{}",
                rsi::research_dispatch(&depth.ok_or("missing research depth")?, json)?
            );
            Ok(0)
        }
        "dispatch" => {
            let mut base = "HEAD".to_string();
            let mut cache = PathBuf::from(".adlc/code-graph.json");
            let mut files_override: Option<usize> = None;
            let mut slices: usize = 1;
            let mut force_ui = false;
            let mut risk_override: Option<String> = None;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--base" => base = next_arg(&args, &mut i, "--base")?,
                    "--cache" => cache = PathBuf::from(next_arg(&args, &mut i, "--cache")?),
                    "--files" => {
                        let raw = next_arg(&args, &mut i, "--files")?;
                        files_override = Some(raw.parse::<usize>().map_err(|_| format!("invalid --files: {raw}"))?);
                    }
                    "--slices" => {
                        let raw = next_arg(&args, &mut i, "--slices")?;
                        slices = raw.parse::<usize>().map_err(|_| format!("invalid --slices: {raw}"))?;
                    }
                    "--ui" => force_ui = true,
                    "--risk" => {
                        let raw = next_arg(&args, &mut i, "--risk")?;
                        if raw != "low" && raw != "high" {
                            return Err(format!("invalid --risk value: {raw} (expected low|high)"));
                        }
                        risk_override = Some(raw);
                    }
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for dispatch: {other}")),
                }
                i += 1;
            }
            let (code, out) = dispatch_plan(
                &base,
                &cache,
                files_override,
                slices,
                force_ui,
                risk_override.as_deref(),
                json_mode,
            );
            println!("{out}");
            Ok(code)
        }
        "state" => {
            let action = args.get(1).map(String::as_str).unwrap_or("show");
            let start_idx = if matches!(action, "show" | "set") { 2 } else { 1 };
            let mut state_path = PathBuf::from(DEFAULT_STATE_PATH);
            let mut json_mode = false;
            let mut stage: Option<u32> = None;
            let mut slice: Option<String> = None;
            let mut retries: Option<u32> = None;
            let mut reset_retries = false;
            let mut status: Option<String> = None;
            let mut i = start_idx;
            while i < args.len() {
                match args[i].as_str() {
                    "--file" => state_path = PathBuf::from(next_arg(&args, &mut i, "--file")?),
                    "--stage" => {
                        let raw = next_arg(&args, &mut i, "--stage")?;
                        stage = Some(raw.parse::<u32>().map_err(|_| format!("invalid --stage: {raw}"))?);
                    }
                    "--slice" => slice = Some(next_arg(&args, &mut i, "--slice")?),
                    "--retries" => {
                        let raw = next_arg(&args, &mut i, "--retries")?;
                        retries = Some(raw.parse::<u32>().map_err(|_| format!("invalid --retries: {raw}"))?);
                    }
                    "--reset-retries" => reset_retries = true,
                    "--status" => status = Some(next_arg(&args, &mut i, "--status")?),
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for state: {other}")),
                }
                i += 1;
            }
            let mut st = load_state(&state_path);
            if action == "set" {
                if let Some(v) = stage { st.stage = v; }
                if let Some(v) = slice { st.active_slice = v; }
                if let Some(v) = retries { st.retries = v; }
                if reset_retries {
                    st.retries = 0;
                    st.same_sig_streak = 0;
                    st.last_error_sig.clear();
                    st.circuit_breaker = false;
                    st.stop_warned = false;
                }
                if let Some(v) = status { st.last_gate_status = v; }
                save_state(&state_path, &st)?;
            }
            println!("{}", format_state(&st, json_mode));
            Ok(0)
        }
        "trace" => {
            let mut trace_path = PathBuf::from(DEFAULT_TRACE_PATH);
            let mut tail: usize = 20;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--file" => trace_path = PathBuf::from(next_arg(&args, &mut i, "--file")?),
                    "--tail" => {
                        let raw = next_arg(&args, &mut i, "--tail")?;
                        tail = raw.parse::<usize>().map_err(|_| format!("invalid --tail: {raw}"))?;
                    }
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for trace: {other}")),
                }
                i += 1;
            }
            println!("{}", format_traces(&trace_path, tail, json_mode));
            Ok(0)
        }
        "dashboard" => {
            let mut output_dir = PathBuf::from(".adlc/console");
            let mut state_path = PathBuf::from(DEFAULT_STATE_PATH);
            let mut trace_path = PathBuf::from(DEFAULT_TRACE_PATH);
            let mut cache_path = PathBuf::from(".adlc/code-graph.json");
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--output" => output_dir = PathBuf::from(next_arg(&args, &mut i, "--output")?),
                    "--state" => state_path = PathBuf::from(next_arg(&args, &mut i, "--state")?),
                    "--trace" => trace_path = PathBuf::from(next_arg(&args, &mut i, "--trace")?),
                    "--cache" => cache_path = PathBuf::from(next_arg(&args, &mut i, "--cache")?),
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for dashboard: {other}")),
                }
                i += 1;
            }
            match build_dashboard(&output_dir, &state_path, &trace_path, &cache_path) {
                Ok(summary_json) => {
                    if json_mode {
                        println!("{summary_json}");
                    } else {
                        println!("[PASS] generated ADLC Console at {}/index.html", output_dir.display());
                    }
                    Ok(0)
                }
                Err(msg) => {
                    if json_mode {
                        println!("{{\"ok\":false,\"error\":{}}}", json::quote(&msg));
                    } else {
                        eprintln!("error: {msg}");
                    }
                    Ok(2)
                }
            }
        }
        "hook" => {
            let Some(kind) = args.get(1).map(String::as_str) else {
                return Err("hook requires subcommand: pre-tool | post-tool | session-start | stop".to_string());
            };
            match kind {
                "pre-tool" => {
                    let mut file: Option<String> = None;
                    let mut content: Option<String> = None;
                    let mut spec = PathBuf::from("SPEC.md");
                    let mut i = 2;
                    while i < args.len() {
                        match args[i].as_str() {
                            "--file" => file = Some(next_arg(&args, &mut i, "--file")?),
                            "--content" => content = Some(next_arg(&args, &mut i, "--content")?),
                            "--spec" => spec = PathBuf::from(next_arg(&args, &mut i, "--spec")?),
                            other => return Err(format!("unknown flag for hook pre-tool: {other}")),
                        }
                        i += 1;
                    }
                    let stdin_payload = if file.is_none() || content.is_none() {
                        read_stdin_if_piped()
                    } else {
                        String::new()
                    };
                    let (code, msg) = hook_pre_tool(
                        file.as_deref(),
                        content.as_deref(),
                        &spec,
                        &stdin_payload,
                    );
                    if !msg.is_empty() {
                        eprintln!("{msg}");
                    }
                    Ok(code)
                }
                "post-tool" => {
                    let mut state_path = PathBuf::from(DEFAULT_STATE_PATH);
                    let mut trace_path = PathBuf::from(DEFAULT_TRACE_PATH);
                    let mut cmd: Option<String> = None;
                    let mut exit_code: Option<i32> = None;
                    let mut err_text: Option<String> = None;
                    let mut i = 2;
                    while i < args.len() {
                        match args[i].as_str() {
                            "--state" => state_path = PathBuf::from(next_arg(&args, &mut i, "--state")?),
                            "--trace" => trace_path = PathBuf::from(next_arg(&args, &mut i, "--trace")?),
                            "--cmd" => cmd = Some(next_arg(&args, &mut i, "--cmd")?),
                            "--exit-code" => {
                                let raw = next_arg(&args, &mut i, "--exit-code")?;
                                exit_code = Some(raw.parse::<i32>().map_err(|_| format!("invalid --exit-code: {raw}"))?);
                            }
                            "--error-text" => err_text = Some(next_arg(&args, &mut i, "--error-text")?),
                            other => return Err(format!("unknown flag for hook post-tool: {other}")),
                        }
                        i += 1;
                    }
                    let stdin_payload = if cmd.is_none() || exit_code.is_none() {
                        read_stdin_if_piped()
                    } else {
                        String::new()
                    };
                    let (code, msg) = hook_post_tool(
                        &state_path,
                        &trace_path,
                        cmd.as_deref(),
                        exit_code,
                        err_text.as_deref(),
                        &stdin_payload,
                    );
                    if !msg.is_empty() {
                        println!("{msg}");
                    }
                    Ok(code)
                }
                "session-start" => {
                    let mut state_path = PathBuf::from(DEFAULT_STATE_PATH);
                    let mut i = 2;
                    while i < args.len() {
                        match args[i].as_str() {
                            "--state" => state_path = PathBuf::from(next_arg(&args, &mut i, "--state")?),
                            other => return Err(format!("unknown flag for hook session-start: {other}")),
                        }
                        i += 1;
                    }
                    println!("{}", hook_session_start(&state_path));
                    Ok(0)
                }
                "stop" => {
                    let mut state_path = PathBuf::from(DEFAULT_STATE_PATH);
                    let mut i = 2;
                    while i < args.len() {
                        match args[i].as_str() {
                            "--state" => state_path = PathBuf::from(next_arg(&args, &mut i, "--state")?),
                            other => return Err(format!("unknown flag for hook stop: {other}")),
                        }
                        i += 1;
                    }
                    let (code, msg) = hook_stop(&state_path);
                    if !msg.is_empty() {
                        println!("{msg}");
                    }
                    Ok(code)
                }
                other => Err(format!("unknown hook subcommand: {other}")),
            }
        }
        "doctor" => {
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for doctor: {other}")),
                }
                i += 1;
            }
            let statuses = doctor_statuses();
            println!("{}", format_doctor(&statuses, json_mode));
            Ok(0)
        }
        other => Err(format!("unknown subcommand: {other} (run `adlc-gate --help`)")),
    }
}

fn main() {
    match run_cli() {
        Ok(code) => process::exit(code),
        Err(msg) => {
            eprintln!("error: {msg}");
            process::exit(2);
        }
    }
}
