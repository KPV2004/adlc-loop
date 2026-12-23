use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::json::{quote, CheckResult};

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn find_on_path(bin: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn home_tool(rel: &str) -> Option<PathBuf> {
    let p = home_dir()?.join(rel);
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

pub struct ToolStatus {
    pub name: &'static str,
    pub path: Option<PathBuf>,
    pub note: &'static str,
}

pub fn doctor_statuses() -> Vec<ToolStatus> {
    vec![
        ToolStatus {
            name: "git",
            path: find_on_path("git"),
            note: "required for diff-check",
        },
        ToolStatus {
            name: "python3",
            path: find_on_path("python3"),
            note: "required for blast-radius & wiki.py",
        },
        ToolStatus {
            name: "index-code.py",
            path: home_tool(".config/herdr-app/mods/wiki-graph/index-code.py"),
            note: "blast-radius code graph",
        },
        ToolStatus {
            name: "markitdown",
            path: home_tool(".local/bin/markitdown").or_else(|| find_on_path("markitdown")),
            note: "document -> markdown (use -o out.md)",
        },
        ToolStatus {
            name: "obscura",
            path: home_tool(".local/bin/obscura").or_else(|| find_on_path("obscura")),
            note: "headless browser & live preview",
        },
        ToolStatus {
            name: "cs",
            path: find_on_path("cs"),
            note: "optional @openai/codex-security diff scan",
        },
        ToolStatus {
            name: "wiki.py",
            path: home_tool("wiki/scripts/wiki.py"),
            note: "shared knowledge wiki index & lint",
        },
    ]
}

pub fn format_doctor(statuses: &[ToolStatus], json_mode: bool) -> String {
    if json_mode {
        let items = statuses
            .iter()
            .map(|s| {
                let path_json = match &s.path {
                    Some(p) => quote(&p.display().to_string()),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"name\":{},\"available\":{},\"path\":{},\"note\":{}}}",
                    quote(s.name),
                    s.path.is_some(),
                    path_json,
                    quote(s.note)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"ok\":true,\"tools\":[{}]}}", items)
    } else {
        let mut lines = Vec::new();
        for s in statuses {
            let state = match &s.path {
                Some(p) => format!("[OK]      {} ({})", p.display(), s.note),
                None => format!("[MISSING] {} ({})", s.name, s.note),
            };
            lines.push(format!("  {:<15} {state}", s.name));
        }
        lines.join("\n")
    }
}

pub fn blast_radius(repo: &Path, limit: u32) -> (i32, String, String) {
    let script = match home_tool(".config/herdr-app/mods/wiki-graph/index-code.py") {
        Some(p) => p,
        None => {
            return (
                2,
                String::new(),
                "index-code.py not found at ~/.config/herdr-app/mods/wiki-graph/index-code.py".to_string(),
            );
        }
    };

    let output = match Command::new("python3")
        .arg(&script)
        .arg(repo)
        .arg(limit.to_string())
        .output()
    {
        Ok(o) => o,
        Err(err) => {
            return (2, String::new(), format!("failed to run python3 index-code.py: {err}"));
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let code = if output.status.success() { 0 } else { 2 };
    (code, stdout, stderr)
}

pub fn security_check(base: &str) -> (i32, CheckResult) {
    let name = "security".to_string();
    let cs_bin = match find_on_path("cs") {
        Some(p) => p,
        None => {
            return (
                0,
                CheckResult {
                    name,
                    status: "skipped",
                    detail: "`cs` (@openai/codex-security) not installed on PATH".to_string(),
                    findings: vec![],
                },
            );
        }
    };

    let output = match Command::new(&cs_bin)
        .args(["scan", "--diff", base])
        .output()
    {
        Ok(o) => o,
        Err(err) => {
            return (
                2,
                CheckResult {
                    name,
                    status: "error",
                    detail: format!("failed to run `cs scan --diff {base}`: {err}"),
                    findings: vec![],
                },
            );
        }
    };

    if output.status.success() {
        return (
            0,
            CheckResult {
                name,
                status: "pass",
                detail: format!("cs scan --diff {base} passed"),
                findings: vec![],
            },
        );
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let summary = if !stderr.is_empty() { stderr } else { stdout };
    (
        1,
        CheckResult {
            name,
            status: "fail",
            detail: format!("cs scan --diff {base} failed: {summary}"),
            findings: vec![],
        },
    )
}
