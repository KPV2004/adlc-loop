use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::Path;

use crate::json::quote;
use crate::tools::blast_radius;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphNode {
    pub id: String,
    pub rel_path: String,
    pub symbols: Vec<String>,
    pub outgoing: Vec<String>,
    pub backlinks: Vec<String>,
}

// Minimal stdlib JSON value parser shared across graph.rs and ui_journey.rs.
#[derive(Clone, Debug)]
pub enum JsonVal {
    Null,
    Bool,
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

pub fn parse_json(input: &str) -> Result<JsonVal, String> {
    Parser::new(input).parse_val()
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_val(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        let &b = self
            .bytes
            .get(self.pos)
            .ok_or_else(|| "unexpected end of JSON".to_string())?;
        match b {
            b'"' => self.parse_str().map(JsonVal::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => self.expect_lit(b"true", JsonVal::Bool),
            b'f' => self.expect_lit(b"false", JsonVal::Bool),
            b'n' => self.expect_lit(b"null", JsonVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            other => Err(format!("unexpected JSON byte: {}", other as char)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err("invalid JSON literal".to_string())
        }
    }

    fn parse_str(&mut self) -> Result<String, String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err("expected '\"'".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| "unterminated escape".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let end = self.pos + 4;
                            if end > self.bytes.len() {
                                return Err("invalid \\u escape".to_string());
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..end])
                                .map_err(|_| "invalid utf8 in \\u escape".to_string())?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| "invalid hex in \\u escape".to_string())?;
                            if let Some(ch) = char::from_u32(code) {
                                out.push(ch);
                            }
                            self.pos = end;
                        }
                        _ => return Err("unknown JSON escape".to_string()),
                    }
                }
                _ => {
                    // Decode UTF-8 sequence cleanly.
                    let start = self.pos - 1;
                    let width = utf8_char_width(b);
                    let end = (start + width).min(self.bytes.len());
                    let s = std::str::from_utf8(&self.bytes[start..end])
                        .map_err(|_| "invalid utf-8 in JSON string".to_string())?;
                    out.push_str(s);
                    self.pos = end;
                }
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn parse_num(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid number".to_string())?;
        let n = s
            .parse::<f64>()
            .map_err(|_| format!("invalid JSON number: {s}"))?;
        Ok(JsonVal::Num(n))
    }

    fn parse_arr(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_val()?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err("expected ',' or ']'".to_string()),
            }
        }
    }

    fn parse_obj(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err("expected ':'".to_string());
            }
            self.pos += 1;
            let val = self.parse_val()?;
            map.insert(key, val);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("expected ',' or '}'".to_string()),
            }
        }
    }
}

fn utf8_char_width(first: u8) -> usize {
    if first & 0x80 == 0 {
        1
    } else if first & 0xE0 == 0xC0 {
        2
    } else if first & 0xF0 == 0xE0 {
        3
    } else {
        4
    }
}

fn get_str(obj: &BTreeMap<String, JsonVal>, key: &str) -> String {
    match obj.get(key) {
        Some(JsonVal::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

fn get_str_vec(obj: &BTreeMap<String, JsonVal>, key: &str) -> Vec<String> {
    match obj.get(key) {
        Some(JsonVal::Arr(arr)) => arr
            .iter()
            .filter_map(|v| match v {
                JsonVal::Str(s) => Some(s.clone()),
                JsonVal::Obj(o) => {
                    let s = get_str(o, "name");
                    if !s.is_empty() {
                        Some(s)
                    } else {
                        let id = get_str(o, "id");
                        if !id.is_empty() { Some(id) } else { None }
                    }
                }
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn parse_nodes(raw_json: &str) -> Result<Vec<GraphNode>, String> {
    let root = Parser::new(raw_json).parse_val()?;
    let obj = match root {
        JsonVal::Obj(m) => m,
        _ => return Err("code graph JSON root must be an object".to_string()),
    };
    let arr = match obj.get("nodes") {
        Some(JsonVal::Arr(a)) => a,
        _ => return Err("code graph JSON missing `nodes` array".to_string()),
    };
    let mut nodes = Vec::with_capacity(arr.len());
    for item in arr {
        if let JsonVal::Obj(m) = item {
            let id = get_str(m, "id");
            let rel_path = {
                let rp = get_str(m, "relPath");
                if rp.is_empty() { id.clone() } else { rp }
            };
            nodes.push(GraphNode {
                id,
                rel_path,
                symbols: get_str_vec(m, "symbols"),
                outgoing: get_str_vec(m, "outgoing"),
                backlinks: get_str_vec(m, "backlinks"),
            });
        }
    }
    Ok(nodes)
}

pub fn load_or_build_graph(
    repo: &Path,
    limit: u32,
    cache_path: &Path,
    refresh: bool,
) -> Result<(String, bool), (i32, String)> {
    if !refresh && cache_path.is_file() {
        match fs::read_to_string(cache_path) {
            Ok(content) if !content.trim().is_empty() => return Ok((content, true)),
            _ => {}
        }
    }

    let (code, stdout, stderr) = blast_radius(repo, limit);
    if code != 0 {
        let msg = if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            "failed to build code graph via index-code.py".to_string()
        };
        return Err((code, msg));
    }

    if let Some(parent) = cache_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    if let Err(err) = fs::write(cache_path, &stdout) {
        return Err((2, format!("failed to write cache {}: {err}", cache_path.display())));
    }

    Ok((stdout, false))
}

fn find_node_index(nodes: &[GraphNode], query: &str) -> Option<usize> {
    let norm = query.trim().trim_start_matches("./");
    nodes
        .iter()
        .position(|n| n.id == norm || n.rel_path == norm)
        .or_else(|| {
            nodes.iter().position(|n| {
                n.rel_path.ends_with(&format!("/{norm}")) || n.id.ends_with(&format!("/{norm}"))
            })
        })
}

pub fn extract_subgraph(nodes: &[GraphNode], target: &str, depth: usize) -> Option<Vec<GraphNode>> {
    let start_idx = find_node_index(nodes, target)?;
    let by_id: BTreeMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start_idx);
    queue.push_back((start_idx, 0usize));

    while let Some((idx, d)) = queue.pop_front() {
        if d >= depth {
            continue;
        }
        let node = &nodes[idx];
        for neighbor in node.outgoing.iter().chain(node.backlinks.iter()) {
            if let Some(&n_idx) = by_id.get(neighbor.as_str()) {
                if visited.insert(n_idx) {
                    queue.push_back((n_idx, d + 1));
                }
            }
        }
    }

    let mut subset: Vec<GraphNode> = visited.into_iter().map(|i| nodes[i].clone()).collect();
    subset.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Some(subset)
}

fn str_arr_json(items: &[String]) -> String {
    let inner = items
        .iter()
        .map(|s| quote(s))
        .collect::<Vec<_>>()
        .join(",");
    format!("[{inner}]")
}

pub fn format_subgraph(
    target: &str,
    cache_path: &Path,
    cache_hit: bool,
    depth: usize,
    subset: &[GraphNode],
    json_mode: bool,
) -> String {
    let read_list: Vec<String> = subset.iter().map(|n| n.rel_path.clone()).collect();
    if json_mode {
        let nodes_json = subset
            .iter()
            .map(|n| {
                format!(
                    "{{\"id\":{},\"relPath\":{},\"symbols\":{},\"outgoing\":{},\"backlinks\":{}}}",
                    quote(&n.id),
                    quote(&n.rel_path),
                    str_arr_json(&n.symbols),
                    str_arr_json(&n.outgoing),
                    str_arr_json(&n.backlinks)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"ok\":true,\"target\":{},\"cache_path\":{},\"cache_hit\":{},\"depth\":{},\"read_list\":{},\"nodes\":[{}]}}",
            quote(target),
            quote(&cache_path.display().to_string()),
            cache_hit,
            depth,
            str_arr_json(&read_list),
            nodes_json
        )
    } else {
        let mut lines = vec![format!(
            "Context for `{target}` (depth={depth}, cache_hit={cache_hit}, {} node(s))",
            subset.len()
        )];
        lines.push(format!("Cache: {}", cache_path.display()));
        lines.push("Read list:".to_string());
        for n in subset {
            let deg = n.outgoing.len() + n.backlinks.len();
            lines.push(format!(
                "  - {} (deg={deg}, out={}, in={})",
                n.rel_path,
                n.outgoing.len(),
                n.backlinks.len()
            ));
        }
        lines.join("\n")
    }
}

pub fn format_summary(
    cache_path: &Path,
    cache_hit: bool,
    nodes: &[GraphNode],
    json_mode: bool,
) -> String {
    let mut hubs: Vec<&GraphNode> = nodes.iter().collect();
    hubs.sort_by(|a, b| {
        let da = a.outgoing.len() + a.backlinks.len();
        let db = b.outgoing.len() + b.backlinks.len();
        db.cmp(&da).then_with(|| a.rel_path.cmp(&b.rel_path))
    });
    hubs.truncate(10);

    if json_mode {
        let hubs_json = hubs
            .iter()
            .map(|n| {
                format!(
                    "{{\"relPath\":{},\"outgoing\":{},\"backlinks\":{}}}",
                    quote(&n.rel_path),
                    n.outgoing.len(),
                    n.backlinks.len()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"ok\":true,\"cache_path\":{},\"cache_hit\":{},\"total_nodes\":{},\"top_hubs\":[{}]}}",
            quote(&cache_path.display().to_string()),
            cache_hit,
            nodes.len(),
            hubs_json
        )
    } else {
        let mut lines = vec![format!(
            "Code graph summary ({} nodes, cache_hit={cache_hit})",
            nodes.len()
        )];
        lines.push(format!("Cache: {}", cache_path.display()));
        lines.push("Top hubs:".to_string());
        for n in hubs {
            lines.push(format!(
                "  - {} (out={}, in={})",
                n.rel_path,
                n.outgoing.len(),
                n.backlinks.len()
            ));
        }
        lines.join("\n")
    }
}
