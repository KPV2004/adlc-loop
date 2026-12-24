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
        "<tr><td colspan=\"3\" class=\"empty\">Clean ledger — no recent failures.</td></tr>".to_string()
    } else {
        recent_rows.join("\n")
    };

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ADLC Console — adlc-gate</title>
<style>
  :root {{ color-scheme: dark light; --bg: #0d1117; --card: #161b22; --border: #30363d; --fg: #e6edf3; --muted: #8b949e; --accent: #e06c4d; --pass: #2dd4bf; --fail: #f85149; }}
  @media (prefers-color-scheme: light) {{ :root {{ --bg: #f6f8fa; --card: #ffffff; --border: #d0d7de; --fg: #1f2328; --muted: #656d76; }} }}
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
      <h2>GateStatusCard</h2>
      <div class="stat-row"><span>Stage</span><strong>{}</strong></div>
      <div class="stat-row"><span>Active slice</span><code>{}</code></div>
      <div class="stat-row"><span>Last gate</span><span class="pill {status_class}">{}</span></div>
      <div class="stat-row"><span>Retries</span><strong>{}/{}</strong></div>
      <div class="stat-row"><span>Circuit breaker</span>{cb_html}</div>
    </div>

    <div class="card">
      <h2>ApprovalActionCard</h2>
      <p class="empty">Local review commands (never auto-merged from dashboard):</p>
      <div class="actions">
        <code class="cmd">adlc-gate risk --json</code>
        <code class="cmd">adlc-gate run --spec SPEC.md --cmd "&lt;verify&gt;"</code>
        <code class="cmd">adlc-gate state set --reset-retries</code>
      </div>
    </div>
  </section>

  <section class="card" style="margin-bottom:16px">
    <h2>TraceChart ({trace_total} total)</h2>
    {bars_html}
    <table style="margin-top:14px">
      <thead><tr><th>Error Sig</th><th>Exit</th><th>Command</th></tr></thead>
      <tbody>{recent_html}</tbody>
    </table>
  </section>

  <section class="card">
    <h2>BlastRadiusTable ({node_count} indexed)</h2>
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
