// Zero-dependency static HTML dashboard generator for Stage 5/6 review.
// Renders GateStatusCard, BlastRadiusTable, TraceChart, and ApprovalActionCard
// from local .adlc/{state.json,traces.jsonl,code-graph.json} with zero network calls.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::graph::{parse_json, parse_nodes, JsonVal};
use crate::json::quote;
use crate::rsi::{load_state, MAX_RETRIES};

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn get_obj_str(m: &BTreeMap<String, JsonVal>, key: &str) -> String {
    match m.get(key) {
        Some(JsonVal::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

fn get_obj_u64(m: &BTreeMap<String, JsonVal>, key: &str) -> u64 {
    match m.get(key) {
        Some(JsonVal::Num(n)) if *n >= 0.0 && n.is_finite() => *n as u64,
        _ => 0,
    }
}

fn local_json(path: &Path) -> Option<BTreeMap<String, JsonVal>> {
    match parse_json(&fs::read_to_string(path).ok()?).ok()? {
        JsonVal::Obj(obj) => Some(obj),
        _ => None,
    }
}

fn operations(dir: &Path) -> String {
    let mut body = String::new();
    let label = |m: &BTreeMap<String, JsonVal>, key: &str| escape_html(&get_obj_str(m, key));
    if let Some(report) = local_json(&dir.join("observations.json")) {
        let calls = get_obj_u64(&report, "calls");
        let missing = get_obj_u64(&report, "unpriced");
        let cost = if missing >= calls {
            "Rate unavailable".to_string()
        } else {
            format!("USD {} · {missing} unpriced", label(&report, "priced_usd"))
        };
        body.push_str(&format!("<div class='card'><h2>Usage and feedback</h2><div class='kpi'><strong>{calls}</strong> usage events · {cost}</div>"));
        if let Some(JsonVal::Arr(groups)) = report.get("usage") {
            for item in groups {
                if let JsonVal::Obj(m) = item {
                    let latency = if get_obj_u64(m, "missing_latency") > 0 {
                        "Latency incomplete".to_string()
                    } else {
                        format!("{} ms total", get_obj_u64(m, "latency_ms"))
                    };
                    body.push_str(&format!(
                        "<details><summary>{} · {} · {} in / {} out</summary>{} · {} · {} cached input · {latency}</details>",
                        label(m,"agent"), label(m,"stage"), get_obj_u64(m,"input_tokens"), get_obj_u64(m,"output_tokens"),
                        label(m,"release"), label(m,"model"), get_obj_u64(m,"cached_input_tokens")));
                }
            }
        }
        if let Some(JsonVal::Arr(items)) = report.get("open") {
            body.push_str(&format!(
                "<h3>Open issues · {} open, {} resolved</h3>",
                items.len(),
                get_obj_u64(&report, "resolved")
            ));
            for item in items {
                if let JsonVal::Obj(m) = item {
                    body.push_str(&format!(
                        "<p>{} · {} · {}</p>",
                        label(m, "severity"),
                        label(m, "release"),
                        label(m, "action")
                    ));
                }
            }
        }
        body.push_str("</div>");
    }
    if let Some(report) = local_json(&dir.join("plan.json")) {
        if let Some(JsonVal::Arr(items)) = report.get("tasks") {
            let done = items
                .iter()
                .filter(|i| matches!(i,JsonVal::Obj(m) if get_obj_str(m,"status")=="done"))
                .count();
            body.push_str(&format!("<div class='card'><h2>Project progress</h2><div class='kpi'><strong>{done}/{}</strong> integrated</div>",items.len()));
            for item in items {
                if let JsonVal::Obj(m) = item {
                    let status = label(m, "status");
                    let deps = match m.get("depends_on") {
                        Some(JsonVal::Arr(ids)) => ids
                            .iter()
                            .filter_map(|v| match v {
                                JsonVal::Str(id) => Some(escape_html(id)),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                            .join(", "),
                        _ => String::new(),
                    };
                    body.push_str(&format!(
                        "<details><summary>{} · {}</summary>{}<br>Dependencies · {}</details>",
                        label(m, "id"),
                        if status.is_empty() {
                            "pending"
                        } else {
                            &status
                        },
                        label(m, "goal"),
                        if deps.is_empty() { "none" } else { &deps }
                    ));
                }
            }
            body.push_str("</div>");
        }
    }
    if body.is_empty() {
        body
    } else {
        format!("<section class='grid'>{body}</section>")
    }
}

fn performance(dir: &Path) -> String {
    #[derive(Default)]
    struct Runs {
        count: usize,
        passed: usize,
        millis: u128,
        errors: usize,
        gates: BTreeMap<String, usize>,
    }
    let mut agents = BTreeMap::new();
    let mut timeline = Vec::new();
    let mut passed = 0;
    let raw = fs::read_to_string(dir.join("metrics.tsv")).unwrap_or_default();
    for row in raw.lines().rev().take(50) {
        let fields: Vec<_> = row.split('\t').collect();
        let [_, code, ms, gate, agent] = fields.as_slice() else {
            continue;
        };
        let Ok(ms) = ms.parse::<u64>() else { continue };
        let (color, result) = match *code {
            "0" => ("pass", "Pass"),
            "1" => ("fail", "Fail"),
            "2" => ("muted", "Environment error"),
            _ => continue,
        };
        let entry = agents.entry(*agent).or_insert_with(Runs::default);
        entry.count += 1;
        entry.millis += u128::from(ms);
        if *code == "0" {
            entry.passed += 1;
            passed += 1;
        } else if *code == "2" {
            entry.errors += 1;
        } else {
            *entry.gates.entry(escape_html(gate)).or_default() += 1;
        }
        timeline.push(format!(
            r#"<span style="background:var(--{color})" role="img" aria-label="{result} · {ms} ms" title="{} · {result} · {ms} ms"></span>"#,
            escape_html(agent)
        ));
    }
    let count = timeline.len();
    timeline.reverse();
    let mut rows = String::new();
    for (agent, runs) in agents {
        let next = if runs.errors > 0 {
            format!("Check environment · {}", runs.errors)
        } else if let Some((gate, n)) = runs.gates.iter().max_by_key(|(_, n)| *n) {
            format!("Inspect {gate} ×{n}")
        } else {
            "Keep monitoring".into()
        };
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}/{}</td><td>{} ms</td><td>{next}</td></tr>",
            escape_html(agent),
            runs.passed,
            runs.count,
            runs.millis / runs.count as u128
        ));
    }
    let mut body = if count == 0 {
        "<p class=empty>No recorded runs. Run a stateful gate to start tracking.</p>".into()
    } else {
        format!(
            r#"<div class="kpi"><strong>{:.0}%</strong> Passed · {passed} of {count}</div>
        <div class="trend">{}</div><div class="empty">Oldest to newest · Latest 50 runs across all agents</div>
        <table><thead><tr><th>Agent</th><th>Passed</th><th>Mean</th><th>Next step</th></tr></thead><tbody>{rows}</tbody></table>"#,
            100.0 * passed as f64 / count as f64,
            timeline.concat()
        )
    };
    if let Some(report) = local_json(&dir.join("comparison.json")) {
        if let (Some(JsonVal::Obj(before)), Some(JsonVal::Obj(after))) =
            (report.get("before"), report.get("after"))
        {
            let summary = |data| {
                format!(
                    "{}/{} passed · {} ms median",
                    get_obj_u64(data, "passed"),
                    get_obj_u64(data, "runs"),
                    match data.get("median_ms") {
                        Some(JsonVal::Num(ms)) => format!("{ms:.3}"),
                        _ => "unknown".to_string(),
                    }
                )
            };
            body.push_str(&format!(
                "<h3>Benchmark comparison</h3>Before · {}<br>After · {}<p>{}</p>",
                summary(before),
                summary(after),
                escape_html(&get_obj_str(&report, "recommendation"))
            ));
            if let Some(JsonVal::Arr(items)) = report.get("regressions") {
                let ids = items
                    .iter()
                    .filter_map(|v| {
                        if let JsonVal::Str(s) = v {
                            Some(escape_html(s))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                if !ids.is_empty() {
                    body.push_str(&format!(
                        "<strong>Regressions · {}</strong>",
                        ids.join(", ")
                    ))
                }
            }
        }
    }
    body
}

fn research(dir: &Path) -> String {
    let raw = fs::read_to_string(dir.join("actual.tsv")).unwrap_or_default();
    let mut results = BTreeMap::new();
    for (id, value) in raw.lines().filter_map(|r| r.split_once('\t')) {
        if results.insert(id, Some(value)).is_some() {
            results.insert(id, None);
        }
    }
    let mut cards = String::new();
    let ledger = fs::read_to_string("RESEARCH.tsv").unwrap_or_default();
    for line in ledger
        .lines()
        .filter(|r| !r.starts_with('#') && !r.trim().is_empty())
    {
        let fields: Vec<_> = line.split('\t').map(str::trim).collect();
        let [id, ac, question, source, version, decision, check, expected] = fields.as_slice()
        else {
            cards.push_str("<p>Invalid research row. Run research-check.</p>");
            continue;
        };
        let (tone, label) = match results.get(id) {
            None => ("muted", "Pending"),
            Some(None) => ("fail", "Duplicate"),
            Some(Some(v)) if v == expected => ("pass", "Match"),
            _ => ("fail", "Regression"),
        };
        cards.push_str(&format!(r#"<details><summary><span class="pill {tone}">{label}</span> <strong>{} · {}</strong> {}</summary>
            <p>{}</p><p>Check · {}</p><code>{} · {}</code></details>"#,escape_html(id),escape_html(ac),escape_html(question),escape_html(decision),escape_html(check),escape_html(source),escape_html(version)));
    }
    if cards.is_empty() {
        cards.push_str(
            "<p class=empty>Add RESEARCH.tsv to link decisions to acceptance criteria.</p>",
        );
    } else {
        cards.push_str(
            "<p class=empty>Snapshot from actual.tsv. Run eval to validate all observations.</p>",
        );
    }
    if let Ok(history) = fs::read_to_string(dir.join("research-history.tsv")) {
        cards.push_str("<h3>Research history</h3>");
        for row in history.lines().rev().take(10) {
            let fields: Vec<_> = row.split('\t').collect();
            if let [at, question, source, status] = fields.as_slice() {
                if at.parse::<u64>().is_ok() {
                    cards.push_str(&format!("<details><summary>{} · {}</summary><code>{}</code><p>Unix time · {at}</p></details>",escape_html(status),escape_html(question),escape_html(source)));
                }
            }
        }
    }
    cards
}

fn knowledge(dir: &Path) -> String {
    let data = local_json(&dir.join("lessons.json"));
    let mut tree = String::new();
    if let Some(JsonVal::Arr(hits)) = data.as_ref().and_then(|o| o.get("results")) {
        for hit in hits.iter().take(8) {
            if let JsonVal::Obj(page) = hit {
                tree.push_str(&format!(
                    "<li><details><summary><code>{} · L{}</code></summary><p>{}</p></details></li>",
                    escape_html(&get_obj_str(page, "path")),
                    get_obj_u64(page, "line"),
                    escape_html(&get_obj_str(page, "excerpt"))
                ));
            }
        }
    }
    if tree.is_empty() {
        "<p class=empty>No linked pages. Save a lessons search as .adlc/lessons.json.</p>".into()
    } else {
        format!("<strong>Wiki matches</strong><ul class=tree>{tree}</ul>")
    }
}

pub fn build_dashboard(
    output_dir: &Path,
    state_path: &Path,
    trace_path: &Path,
    cache_path: &Path,
) -> Result<String, String> {
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("failed to create {}: {e}", output_dir.display()))?;

    let state = load_state(state_path);
    let status_class = match state.last_gate_status.as_str() {
        "pass" => "pass",
        "fail" => "fail",
        "error" => "error",
        _ => "muted",
    };
    let slice_label = if state.active_slice.is_empty() {
        "-"
    } else {
        &state.active_slice
    };
    let cb_html = if state.circuit_breaker {
        "<span class=\"pill fail\">TRIPPED</span>"
    } else {
        "<span class=\"pill pass\">OK</span>"
    };

    // BlastRadiusTable from cached code-graph.json
    let (node_count, blast_rows) = match fs::read_to_string(cache_path)
        .ok()
        .and_then(|raw| parse_nodes(&raw).ok())
    {
        Some(mut nodes) => {
            let total = nodes.len();
            nodes.sort_by(|a, b| {
                let da = a.outgoing.len() + a.backlinks.len();
                let db = b.outgoing.len() + b.backlinks.len();
                db.cmp(&da).then_with(|| a.rel_path.cmp(&b.rel_path))
            });
            let rows: String = nodes
                .iter()
                .take(15)
                .map(|n| {
                    let deg = n.outgoing.len() + n.backlinks.len();
                    format!(
                        "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td><strong>{}</strong></td></tr>",
                        escape_html(&n.rel_path),
                        n.outgoing.len(),
                        n.backlinks.len(),
                        deg
                    )
                })
                .collect();
            (total, rows)
        }
        None => (
            0,
            "<tr><td colspan=\"4\" class=\"empty\">No .adlc/code-graph.json found. Run <code>adlc-gate context</code> first.</td></tr>".to_string(),
        ),
    };

    // TraceChart from .adlc/traces.jsonl
    let mut trace_total = 0usize;
    let mut sig_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut recent_rows = Vec::new();
    if let Ok(raw) = fs::read_to_string(trace_path) {
        let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
        trace_total = lines.len();
        for line in &lines {
            if let Ok(JsonVal::Obj(m)) = parse_json(line) {
                let sig = get_obj_str(&m, "error_sig");
                if !sig.is_empty() {
                    *sig_counts.entry(sig).or_insert(0) += 1;
                }
            }
        }
        for line in lines.iter().rev().take(8) {
            if let Ok(JsonVal::Obj(m)) = parse_json(line) {
                let cmd = escape_html(&get_obj_str(&m, "cmd"));
                let sig = escape_html(&get_obj_str(&m, "error_sig"));
                let code = get_obj_u64(&m, "exit_code");
                recent_rows.push(format!(
                    "<tr><td><code>{sig}</code></td><td>{code}</td><td><code>{cmd}</code></td></tr>"
                ));
            }
        }
    }

    let mut top_sigs: Vec<(String, usize)> = sig_counts.into_iter().collect();
    top_sigs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let max_count = top_sigs.first().map(|(_, c)| *c).unwrap_or(1).max(1);
    let bars_html = if top_sigs.is_empty() {
        "<p class=\"empty\">No failure traces recorded yet.</p>".to_string()
    } else {
        top_sigs
            .iter()
            .take(6)
            .map(|(sig, count)| {
                let pct = ((*count as f64 / max_count as f64) * 100.0).round() as usize;
                format!(
                    "<div class=\"bar-row\"><code>{}</code><div class=\"bar-track\"><div class=\"bar-fill\" style=\"width:{pct}%\"></div></div><span>{}x</span></div>",
                    escape_html(sig),
                    count
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let recent_html = if recent_rows.is_empty() {
        "<tr><td colspan=\"3\" class=\"empty\">Clean ledger — no recent failures.</td></tr>"
            .to_string()
    } else {
        recent_rows.join("\n")
    };

    let dir = state_path.parent().unwrap_or_else(|| Path::new(".adlc"));
    let activity = operations(dir);
    let agents = performance(dir);
    let evidence = research(dir);
    let wiki = knowledge(dir);
    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ADLC Console — adlc-gate</title>
<style>
  :root {{ color-scheme: dark light; --bg: #0d1117; --card: #161b22; --border: #30363d; --fg: #e6edf3; --muted: #8b949e; --accent: #e06c4d; --pass: #2dd4bf; --fail: #f85149; }}
  @media (prefers-color-scheme: light) {{ :root {{ --bg: #f6f8fa; --card: #ffffff; --border: #d0d7de; --fg: #1f2328; --muted: #565f69; --pass:#086758; --fail:#ac2825; --accent:#bc4826; }} }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--fg); line-height: 1.5; }}
  main {{ max-width: 1080px; margin: 0 auto; padding: 32px 20px 64px; }}
  header {{ display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 24px; border-bottom: 1px solid var(--border); padding-bottom: 12px; }}
  h1 {{ margin: 0; font-size: 20px; }}
  h2 {{ margin: 0 0 12px; font-size: 14px; text-transform: uppercase; letter-spacing: .04em; color: var(--muted); }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 16px; margin-bottom: 16px; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; padding: 18px; }}
  .stat-row {{ display: flex; justify-content: space-between; padding: 6px 0; border-bottom: 1px dashed var(--border); }}
  .stat-row:last-child {{ border-bottom: 0; }}
  .pill {{ display: inline-block; padding: 2px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; text-transform: uppercase; }}
  .pill.pass {{ background: rgba(45,212,191,.16); color: var(--pass); }}
  .pill.fail, .pill.error {{ background: rgba(248,81,73,.16); color: var(--fail); }}
  .pill.muted {{ background: rgba(139,148,158,.18); color: var(--muted); }}
  table {{ width: 100%; border-collapse: collapse; font-size: 13px; }}
  th, td {{ text-align: left; padding: 8px 6px; border-bottom: 1px solid var(--border); }}
  th {{ color: var(--muted); font-weight: 500; }}
  code {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; }}
  .bar-row {{ display: grid; grid-template-columns: 110px 1fr 40px; align-items: center; gap: 10px; margin: 8px 0; font-size: 12px; }}
  .bar-track {{ height: 8px; background: var(--border); border-radius: 999px; overflow: hidden; }}
  .bar-fill {{ height: 100%; background: var(--accent); }}
  .actions {{ display: grid; gap: 8px; }}
  .cmd {{ display: block; background: var(--bg); border: 1px solid var(--border); border-radius: 6px; padding: 8px 10px; overflow-x: auto; }}
  .empty {{ color: var(--muted); font-size: 13px; }}
  .card {{ min-width:0; overflow-wrap:anywhere; }}
  header {{ flex-wrap:wrap; gap:8px; }}
  h3 {{ font-size:15px; margin:20px 0 8px; }}
  details {{ border-bottom:1px solid var(--border); padding:10px 0; }}
  summary {{ cursor:pointer; }}
  summary:hover, summary:focus-visible {{ color:var(--accent); }}
  .kpi {{ display:flex; align-items:baseline; gap:12px; }}
  .kpi strong {{ font-size:36px; font-variant-numeric:tabular-nums; }}
  .trend {{ display:flex; gap:2px; margin:8px 0; }}
  .trend span {{ flex:1; max-width:32px; height:22px; border-radius:3px; }}
  .tree {{ list-style:none; padding:0 0 0 14px; margin:0; }}
  .tree li {{ border-left:1px solid var(--border); padding-left:20px; position:relative; }}
  .tree li::before {{ content:""; position:absolute; left:-1px; top:22px; width:14px; border-top:1px solid var(--border); }}
  .tree li:last-child {{ border-left-color:transparent; }}
  .tree li:last-child::before {{ top:0; height:22px; border:solid var(--border); border-width:0 0 1px 1px; }}
  @media(max-width:620px) {{ .grid {{ grid-template-columns:minmax(0,1fr); }} main {{ padding:18px 12px; }} .card {{ padding:12px; }} th,td {{ padding:7px 3px; }} }}
</style>
</head>
<body>
<main>
  <header>
    <h1>ADLC Console</h1>
    <span class="empty">generated by <code>adlc-gate dashboard</code> · zero network</span>
  </header>

  <section class="grid">
    <div class="card">
      <h2 id="GateStatusCard">Gate status</h2>
      <div class="stat-row"><span>Stage</span><strong>{}</strong></div>
      <div class="stat-row"><span>Active slice</span><code>{}</code></div>
      <div class="stat-row"><span>Last gate</span><span class="pill {status_class}">{}</span></div>
      <div class="stat-row"><span>Retries</span><strong>{}/{}</strong></div>
      <div class="stat-row"><span>Circuit breaker</span>{cb_html}</div>
    </div>

    <div class="card">
      <h2 id="ApprovalActionCard">Review commands</h2>
      <p class="empty">Local review commands (never auto-merged from dashboard):</p>
      <div class="actions">
        <code class="cmd">adlc-gate risk --json</code>
        <code class="cmd">adlc-gate run --spec SPEC.md --cmd "&lt;verify&gt;"</code>
        <code class="cmd">adlc-gate state set --reset-retries</code>
      </div>
    </div>
  </section>

  {activity}
  <section class="grid">
    <div class="card"><h2>Agent performance</h2>{agents}</div>
    <div class="card"><h2>Evidence &amp; evaluations</h2>{evidence}<h3>Knowledge links</h3>{wiki}</div>
  </section>

  <section class="card" style="margin-bottom:16px">
    <h2 id="TraceChart">Failure history ({trace_total} total)</h2>
    {bars_html}
    <table style="margin-top:14px">
      <thead><tr><th>Error Sig</th><th>Exit</th><th>Command</th></tr></thead>
      <tbody>{recent_html}</tbody>
    </table>
  </section>

  <section class="card">
    <h2 id="BlastRadiusTable">Code dependencies ({node_count} indexed)</h2>
    <table>
      <thead><tr><th>File</th><th>Out</th><th>In</th><th>Degree</th></tr></thead>
      <tbody>{blast_rows}</tbody>
    </table>
  </section>
</main>
</body>
</html>
"#,
        state.stage,
        escape_html(slice_label),
        escape_html(&state.last_gate_status),
        state.retries,
        MAX_RETRIES,
    );

    let index_path = output_dir.join("index.html");
    fs::write(&index_path, html)
        .map_err(|e| format!("failed to write {}: {e}", index_path.display()))?;

    Ok(format!(
        "{{\"ok\":true,\"output\":{},\"nodes\":{},\"traces\":{}}}",
        quote(&index_path.display().to_string()),
        node_count,
        trace_total
    ))
}
