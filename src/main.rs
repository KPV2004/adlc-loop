mod checks;
mod graph;
mod indexer;
mod json;
mod sha256;
mod tools;
mod ui_journey;

use std::env;
use std::path::PathBuf;
use std::process;

use checks::{compute_exit_code, diff_check, run_all, spec_check};
use graph::{extract_subgraph, format_subgraph, format_summary, load_or_build_graph, parse_nodes};
use json::{report_json, CheckResult};
use tools::{blast_radius, doctor_statuses, format_doctor, security_check};
use ui_journey::{build_site, format_inspect, validate_journey};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "\
adlc-gate {VERSION}
Deterministic gate and tool-wrapper core for the adlc-loop orchestrator skill.

USAGE:
  adlc-gate run [--spec PATH] [--base REF] [--cmd CMD] [--skip-diff] [--json]
  adlc-gate spec-check [--spec PATH] [--json]
  adlc-gate diff-check [--base REF] [--json]
  adlc-gate blast-radius [--repo PATH] [--limit N] [--json]
  adlc-gate context [--repo PATH] [--limit N] [--file REL_PATH] [--depth N] [--cache PATH] [--refresh] [--json]
  adlc-gate ui-journey inspect <FILE...> [--json]
  adlc-gate ui-journey validate <JOURNEY_JSON> [--json]
  adlc-gate ui-journey build <JOURNEY_JSON> --output <DIR> [--runtime-dir <DIR>] [--json]
  adlc-gate security [--base REF] [--json]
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
        "run" => {
            let mut spec = PathBuf::from("SPEC.md");
            let mut base = "HEAD".to_string();
            let mut cmd: Option<String> = None;
            let mut skip_diff = false;
            let mut json_mode = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--spec" => spec = PathBuf::from(next_arg(&args, &mut i, "--spec")?),
                    "--base" => base = next_arg(&args, &mut i, "--base")?,
                    "--cmd" => cmd = Some(next_arg(&args, &mut i, "--cmd")?),
                    "--skip-diff" => skip_diff = true,
                    "--json" => json_mode = true,
                    other => return Err(format!("unknown flag for run: {other}")),
                }
                i += 1;
            }
            let (code, checks) = run_all(&spec, &base, cmd.as_deref(), skip_diff);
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
