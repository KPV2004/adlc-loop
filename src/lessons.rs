//! Read-only lookup of prior decisions in compiled wiki pages.
use crate::json::quote;
use std::{cmp::Reverse, env, fs, io, path::PathBuf};

pub fn cli(args: &[String]) -> Result<i32, String> {
    let mut args = args.iter().map(String::as_str);
    let mut root = env::var_os("HOME").map(|home| PathBuf::from(home).join("wiki/wiki"));
    let mut query = "";
    let mut json = false;
    while let Some(flag) = args.next() {
        match flag {
            "--wiki" => root = Some(PathBuf::from(args.next().ok_or("missing wiki directory")?)),
            "--query" => query = args.next().ok_or("missing query")?.trim(),
            "--json" => json = true,
            _ => return Err(format!("unknown lessons flag: {flag}")),
        }
    }
    if query.is_empty() || query.starts_with("--") {
        return Err("lessons requires --query TERM".into());
    }
    let root = root.ok_or("set HOME or supply --wiki DIR")?;
    if root.is_symlink() {
        return Err("supply a real wiki directory".into());
    }
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    let mut found_dir = false;
    for group in ["projects", "topics"] {
        let dir = root.join(group);
        match fs::symlink_metadata(&dir) {
            Ok(meta) if meta.is_dir() => found_dir = true,
            Ok(_) => continue,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        }
        let pages = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for page in pages {
            let page = page.map_err(|e| e.to_string())?;
            let path = page.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md")
                || !page.file_type().map_err(|e| e.to_string())?.is_file()
            {
                continue;
            }
            let name = page.file_name().to_string_lossy().into_owned();
            let body = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut matches = body.lines().enumerate().filter_map(|(number, line)| {
                let text = line.trim();
                let lower = text.to_lowercase();
                let (prefix, _) = lower.split_once(&needle)?;
                Some((number, text, prefix.chars().count()))
            });
            if let Some((line, text, offset)) = matches.next() {
                let score =
                    1 + matches.count() + 5 * usize::from(name.to_lowercase().contains(&needle));
                let start = text
                    .char_indices()
                    .nth(offset.saturating_sub(60))
                    .map_or(0, |(byte, _)| byte);
                let excerpt: String = text[start..].chars().take(180).collect();
                hits.push((Reverse(score), format!("{group}/{name}"), line + 1, excerpt));
            }
        }
    }
    if !found_dir {
        return Err(format!(
            "no projects or topics directory under {}",
            root.display()
        ));
    }
    hits.sort();
    hits.truncate(8);
    if json {
        let results = hits
            .iter()
            .map(|(_, path, line, excerpt)| {
                format!(
                    r#"{{"path":{},"line":{line},"excerpt":{}}}"#,
                    quote(path),
                    quote(excerpt)
                )
            })
            .collect::<Vec<_>>();
        println!(r#"{{"ok":true,"results":[{}]}}"#, results.join(","));
    } else if hits.is_empty() {
        println!("No matching wiki pages.");
    } else {
        for (_, path, line, excerpt) in hits {
            println!("{path}:{line} {excerpt}");
        }
    }
    Ok(0)
}
