// Pure-Rust code graph indexer (replaces external index-code.py).
// Produces JSON compatible with `src/graph.rs` and Herdr wiki-graph.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::json::quote;

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".venv",
    "__pycache__",
    ".adlc",
    ".turbo",
    ".cache",
];

const SOURCE_EXTS: &[&str] = &[
    "ts", "tsx", "js", "jsx", "mjs", "cjs", "rs", "py", "go",
];

const MAX_FILE_BYTES: u64 = 512 * 1024;

struct RawNode {
    id: String,
    short_name: String,
    abs_path: PathBuf,
    group: &'static str,
    symbols: Vec<String>,
    raw_imports: Vec<String>,
    outgoing: BTreeSet<String>,
    backlinks: BTreeSet<String>,
}

pub fn index_repo_json(repo: &Path, limit: usize) -> Result<String, String> {
    let root = fs::canonicalize(repo)
        .map_err(|e| format!("cannot access repo {}: {e}", repo.display()))?;
    let name = root
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("repo")
        .to_string();

    let mut files = Vec::new();
    walk_files(&root, &root, &mut files);
    files.sort();

    let total_files = files.len();
    let truncated = total_files > limit;
    files.truncate(limit);

    let mut id_set: BTreeSet<String> = BTreeSet::new();
    let mut nodes: Vec<RawNode> = Vec::with_capacity(files.len());
    for rel in files {
        let abs_path = root.join(&rel);
        let id = rel_to_posix(&rel);
        let short_name = rel
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&id)
            .to_string();
        let ext = rel
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let group = group_for_ext(&ext);

        let content = fs::metadata(&abs_path)
            .ok()
            .filter(|m| m.len() <= MAX_FILE_BYTES)
            .and_then(|_| fs::read_to_string(&abs_path).ok())
            .unwrap_or_default();

        let (symbols, raw_imports) = extract_symbols_and_imports(&ext, &content);
        id_set.insert(id.clone());
        nodes.push(RawNode {
            id,
            short_name,
            abs_path,
            group,
            symbols,
            raw_imports,
            outgoing: BTreeSet::new(),
            backlinks: BTreeSet::new(),
        });
    }

    // Resolve edges against indexed files.
    let by_stem: BTreeMap<String, Vec<String>> = {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in &nodes {
            if let Some(stem) = Path::new(&n.id).file_stem().and_then(|s| s.to_str()) {
                map.entry(stem.to_string()).or_default().push(n.id.clone());
            }
        }
        map
    };

    let mut edges: Vec<(String, String)> = Vec::new();
    for n in &nodes {
        let parent = Path::new(&n.id).parent().unwrap_or_else(|| Path::new(""));
        for imp in &n.raw_imports {
            if let Some(target) = resolve_import(&n.id, parent, imp, &id_set, &by_stem) {
                if target != n.id {
                    edges.push((n.id.clone(), target));
                }
            }
        }
    }

    let id_to_idx: BTreeMap<String, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.clone(), i))
        .collect();

    for (from, to) in edges {
        if let (Some(&fi), Some(&ti)) = (id_to_idx.get(&from), id_to_idx.get(&to)) {
            nodes[fi].outgoing.insert(to);
            nodes[ti].backlinks.insert(from);
        }
    }

    let nodes_json = nodes
        .iter()
        .map(|n| {
            let syms = str_arr(&n.symbols);
            let outs = str_arr(&n.outgoing.iter().cloned().collect::<Vec<_>>());
            let backs = str_arr(&n.backlinks.iter().cloned().collect::<Vec<_>>());
            let degree = n.outgoing.len() + n.backlinks.len();
            format!(
                "{{\"id\":{},\"shortName\":{},\"title\":{},\"relPath\":{},\"path\":{},\"group\":{},\"summary\":\"\",\"symbols\":{},\"outgoing\":{},\"backlinks\":{},\"degree\":{}}}",
                quote(&n.id),
                quote(&n.short_name),
                quote(&n.short_name),
                quote(&n.id),
                quote(&n.abs_path.display().to_string()),
                quote(n.group),
                syms,
                outs,
                backs,
                degree
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    Ok(format!(
        "{{\"root\":{},\"name\":{},\"totalFiles\":{},\"truncated\":{},\"nodes\":[{}]}}",
        quote(&root.display().to_string()),
        quote(&name),
        total_files,
        truncated,
        nodes_json
    ))
}

fn str_arr(items: &[String]) -> String {
    let inner = items.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",");
    format!("[{inner}]")
}

fn walk_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if path.is_dir() {
            if SKIP_DIRS.iter().any(|skip| *skip == name.as_ref()) {
                continue;
            }
            walk_files(root, &path, out);
        } else if path.is_file() {
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if SOURCE_EXTS.contains(&ext.as_str()) {
                if let Ok(rel) = path.strip_prefix(root) {
                    out.push(rel.to_path_buf());
                }
            }
        }
    }
}

fn rel_to_posix(rel: &Path) -> String {
    rel.components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect::<Vec<_>>()
        .join("/")
}

fn group_for_ext(ext: &str) -> &'static str {
    match ext {
        "ts" | "tsx" => "ts",
        "js" | "jsx" | "mjs" | "cjs" => "js",
        "rs" => "rust",
        "py" => "python",
        "go" => "go",
        _ => "code",
    }
}

fn extract_symbols_and_imports(ext: &str, content: &str) -> (Vec<String>, Vec<String>) {
    let mut symbols = BTreeSet::new();
    let mut imports = BTreeSet::new();

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') {
            continue;
        }
        match ext {
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => {
                if let Some(sym) = extract_after_prefixes(
                    line,
                    &[
                        "export async function ",
                        "export function ",
                        "export default function ",
                        "export class ",
                        "export interface ",
                        "export type ",
                        "export const ",
                        "function ",
                        "class ",
                    ],
                ) {
                    symbols.insert(sym);
                }
                if line.starts_with("import ") || line.starts_with("export ") {
                    if let Some(spec) = extract_quoted_after(line, " from ") {
                        imports.insert(spec);
                    }
                }
                if let Some(spec) = extract_quoted_after(line, "require(") {
                    imports.insert(spec);
                }
            }
            "rs" => {
                if let Some(sym) = extract_after_prefixes(
                    line,
                    &[
                        "pub async fn ",
                        "pub fn ",
                        "pub struct ",
                        "pub enum ",
                        "pub trait ",
                        "pub type ",
                        "fn ",
                    ],
                ) {
                    symbols.insert(sym);
                }
                if let Some(m) = line
                    .strip_prefix("mod ")
                    .or_else(|| line.strip_prefix("pub mod "))
                {
                    let ident = take_ident(m);
                    if !ident.is_empty() {
                        imports.insert(format!("rs_mod:{ident}"));
                    }
                }
                if let Some(u) = line
                    .strip_prefix("use crate::")
                    .or_else(|| line.strip_prefix("pub use crate::"))
                {
                    let ident = take_ident(u);
                    if !ident.is_empty() {
                        imports.insert(format!("rs_crate:{ident}"));
                    }
                }
            }
            "py" => {
                if let Some(sym) = extract_after_prefixes(line, &["def ", "async def ", "class "]) {
                    symbols.insert(sym);
                }
                if let Some(rest) = line.strip_prefix("from ") {
                    let mod_name = rest.split_whitespace().next().unwrap_or("");
                    if !mod_name.is_empty() {
                        imports.insert(format!("py:{mod_name}"));
                    }
                }
            }
            "go" => {
                if let Some(sym) = extract_after_prefixes(line, &["func ", "type "]) {
                    symbols.insert(sym);
                }
            }
            _ => {}
        }
    }

    (
        symbols.into_iter().take(24).collect(),
        imports.into_iter().collect(),
    )
}

fn extract_after_prefixes(line: &str, prefixes: &[&str]) -> Option<String> {
    for p in prefixes {
        if let Some(rest) = line.strip_prefix(p) {
            let ident = take_ident(rest);
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    None
}

fn take_ident(s: &str) -> String {
    s.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

fn extract_quoted_after(line: &str, marker: &str) -> Option<String> {
    let idx = line.find(marker)?;
    let rest = line[idx + marker.len()..].trim_start();
    let quote_ch = rest.chars().next()?;
    if quote_ch != '\'' && quote_ch != '"' {
        return None;
    }
    let inner = &rest[1..];
    let end = inner.find(quote_ch)?;
    Some(inner[..end].to_string())
}

fn normalize_rel(base: &Path, rel: &str) -> String {
    let mut parts: Vec<String> = base
        .components()
        .filter_map(|c| match c {
            Component::Normal(os) => os.to_str().map(String::from),
            _ => None,
        })
        .collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other.to_string()),
        }
    }
    parts.join("/")
}

fn resolve_import(
    _from_id: &str,
    parent: &Path,
    imp: &str,
    id_set: &BTreeSet<String>,
    by_stem: &BTreeMap<String, Vec<String>>,
) -> Option<String> {
    if let Some(m) = imp.strip_prefix("rs_mod:") {
        let candidates = [
            normalize_rel(parent, &format!("{m}.rs")),
            normalize_rel(parent, &format!("{m}/mod.rs")),
            format!("src/{m}.rs"),
            format!("src/{m}/mod.rs"),
        ];
        return candidates.into_iter().find(|c| id_set.contains(c));
    }
    if let Some(m) = imp.strip_prefix("rs_crate:") {
        let candidates = [format!("src/{m}.rs"), format!("src/{m}/mod.rs")];
        return candidates.into_iter().find(|c| id_set.contains(c));
    }
    if let Some(m) = imp.strip_prefix("py:") {
        let clean = m.trim_start_matches('.').replace('.', "/");
        if clean.is_empty() {
            return None;
        }
        let candidates = [
            normalize_rel(parent, &format!("{clean}.py")),
            format!("{clean}.py"),
        ];
        return candidates
            .into_iter()
            .find(|c| id_set.contains(c))
            .or_else(|| {
                let last = clean.rsplit('/').next()?;
                by_stem.get(last).and_then(|v| {
                    if v.len() == 1 { Some(v[0].clone()) } else { None }
                })
            });
    }

    if imp.starts_with('.') {
        let base = normalize_rel(parent, imp);
        if id_set.contains(&base) {
            return Some(base);
        }
        for ext in [".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs"] {
            let c = format!("{base}{ext}");
            if id_set.contains(&c) {
                return Some(c);
            }
        }
        for ext in [".ts", ".tsx", ".js", ".jsx"] {
            let c = format!("{base}/index{ext}");
            if id_set.contains(&c) {
                return Some(c);
            }
        }
    }
    None
}
