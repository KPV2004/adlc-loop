// Pure-Rust ui-journey-review CLI core (replaces build.py & inspect/validate helpers).
// Zero external crates: PNG/JPEG/WebP dimension parsing + SHA-256 + schemaVersion 2 validator + static exporter.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::graph::{parse_json, JsonVal};
use crate::json::quote;
use crate::sha256::sha256_hex;

const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const FONT_FILE: &str = "mona-sans.woff2";

pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub format: &'static str,
    pub bytes: usize,
    pub sha256: String,
}

pub fn read_image_dimensions(buf: &[u8]) -> Result<(u32, u32, &'static str), String> {
    if buf.len() < 12 {
        return Err("unsupported or truncated image buffer".to_string());
    }

    // PNG: 8-byte signature + IHDR width/height at offsets 16..24
    if buf.len() >= 24 && &buf[0..8] == PNG_SIG {
        let w = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]);
        let h = u32::from_be_bytes([buf[20], buf[21], buf[22], buf[23]]);
        return Ok((w, h, "png"));
    }

    // WebP: RIFF....WEBP followed by VP8X / VP8L / VP8 chunk
    if &buf[0..4] == b"RIFF" && &buf[8..12] == b"WEBP" {
        let chunk = &buf[12..16];
        if chunk == b"VP8X" && buf.len() >= 30 {
            let w = 1 + (buf[24] as u32 | ((buf[25] as u32) << 8) | ((buf[26] as u32) << 16));
            let h = 1 + (buf[27] as u32 | ((buf[28] as u32) << 8) | ((buf[29] as u32) << 16));
            return Ok((w, h, "webp"));
        }
        if chunk == b"VP8L" && buf.len() >= 25 && buf[20] == 0x2F {
            let bits = u32::from_le_bytes([buf[21], buf[22], buf[23], buf[24]]);
            let w = (bits & 0x3FFF) + 1;
            let h = ((bits >> 14) & 0x3FFF) + 1;
            return Ok((w, h, "webp"));
        }
        if chunk == b"VP8 " && buf.len() >= 30 {
            let w = u16::from_le_bytes([buf[26], buf[27]]) as u32 & 0x3FFF;
            let h = u16::from_le_bytes([buf[28], buf[29]]) as u32 & 0x3FFF;
            return Ok((w, h, "webp"));
        }
    }

    // JPEG: SOI (0xFF 0xD8) followed by SOF0..SOF15 markers
    if buf[0] == 0xFF && buf[1] == 0xD8 {
        let mut offset = 2usize;
        let n = buf.len();
        while offset + 4 <= n {
            while offset < n && buf[offset] != 0xFF {
                offset += 1;
            }
            while offset < n && buf[offset] == 0xFF {
                offset += 1;
            }
            if offset >= n {
                break;
            }
            let marker = buf[offset];
            offset += 1;
            if marker == 0xD9 || marker == 0xDA {
                break;
            }
            if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
                continue;
            }
            if offset + 2 > n {
                break;
            }
            let seg_len = u16::from_be_bytes([buf[offset], buf[offset + 1]]) as usize;
            if seg_len < 2 || offset + seg_len > n {
                break;
            }
            let is_sof = (0xC0..=0xC3).contains(&marker)
                || (0xC5..=0xC7).contains(&marker)
                || (0xC9..=0xCB).contains(&marker)
                || (0xCD..=0xCF).contains(&marker);
            if is_sof && offset + 7 <= n {
                let h = u16::from_be_bytes([buf[offset + 3], buf[offset + 4]]) as u32;
                let w = u16::from_be_bytes([buf[offset + 5], buf[offset + 6]]) as u32;
                return Ok((w, h, "jpeg"));
            }
            offset += seg_len;
        }
    }

    Err("unrecognized raster image format (expected PNG, JPEG, or WebP)".to_string())
}

pub fn inspect_file(path: &Path) -> Result<ImageInfo, String> {
    let buf = fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let (width, height, format) = read_image_dimensions(&buf)?;
    Ok(ImageInfo {
        width,
        height,
        format,
        bytes: buf.len(),
        sha256: sha256_hex(&buf),
    })
}

pub fn format_inspect(paths: &[PathBuf], json_mode: bool) -> (i32, String) {
    let mut results = Vec::new();
    let mut had_err = false;
    for p in paths {
        match inspect_file(p) {
            Ok(info) => {
                if json_mode {
                    results.push(format!(
                        "{{\"path\":{},\"width\":{},\"height\":{},\"format\":{},\"bytes\":{},\"sha256\":{}}}",
                        quote(&p.display().to_string()),
                        info.width,
                        info.height,
                        quote(info.format),
                        info.bytes,
                        quote(&info.sha256)
                    ));
                } else {
                    results.push(format!(
                        "{}  {}x{}  {}  {}B  sha256:{}",
                        p.display(),
                        info.width,
                        info.height,
                        info.format,
                        info.bytes,
                        info.sha256
                    ));
                }
            }
            Err(err) => {
                had_err = true;
                if json_mode {
                    results.push(format!(
                        "{{\"path\":{},\"error\":{}}}",
                        quote(&p.display().to_string()),
                        quote(&err)
                    ));
                } else {
                    results.push(format!("ERR {}  {err}", p.display()));
                }
            }
        }
    }
    let code = if had_err { 1 } else { 0 };
    if json_mode {
        (code, format!("{{\"ok\":{},\"images\":[{}]}}", !had_err, results.join(",")))
    } else {
        (code, results.join("\n"))
    }
}

fn require_str<'a>(obj: &'a BTreeMap<String, JsonVal>, key: &str, ctx: &str) -> Result<&'a str, String> {
    match obj.get(key) {
        Some(JsonVal::Str(s)) if !s.trim().is_empty() => Ok(s.as_str()),
        _ => Err(format!("{ctx}: `{key}` is required")),
    }
}

fn require_obj<'a>(obj: &'a BTreeMap<String, JsonVal>, key: &str, ctx: &str) -> Result<&'a BTreeMap<String, JsonVal>, String> {
    match obj.get(key) {
        Some(JsonVal::Obj(m)) => Ok(m),
        _ => Err(format!("{ctx}: `{key}` object is required")),
    }
}

fn require_num(obj: &BTreeMap<String, JsonVal>, key: &str, ctx: &str) -> Result<f64, String> {
    match obj.get(key) {
        Some(JsonVal::Num(n)) if n.is_finite() => Ok(*n),
        _ => Err(format!("{ctx}: `{key}` must be a finite number")),
    }
}

fn is_valid_node_id(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn is_safe_asset_path(src: &str) -> bool {
    let p = Path::new(src);
    if p.is_absolute() {
        return false;
    }
    let mut comps = p.components();
    match comps.next() {
        Some(Component::Normal(first)) if first == "assets" => {}
        _ => return false,
    }
    comps.all(|c| matches!(c, Component::Normal(_)))
}

pub struct ValidatedJourney {
    pub title: String,
    pub raw_json: String,
    pub asset_files: BTreeMap<String, PathBuf>,
    pub node_count: usize,
    pub screen_count: usize,
}

pub fn validate_journey(journey_path: &Path) -> Result<ValidatedJourney, String> {
    let base = journey_path
        .parent()
        .ok_or_else(|| "journey path has no parent directory".to_string())?;
    let base_canon = fs::canonicalize(base)
        .map_err(|e| format!("cannot access journey dir {}: {e}", base.display()))?;
    let raw_json = fs::read_to_string(journey_path)
        .map_err(|e| format!("cannot read {}: {e}", journey_path.display()))?;
    let root_val = parse_json(&raw_json)?;
    let root = match &root_val {
        JsonVal::Obj(m) => m,
        _ => return Err("journey JSON must be an object".to_string()),
    };

    match root.get("schemaVersion") {
        Some(JsonVal::Num(n)) if (*n - 2.0).abs() < f64::EPSILON => {}
        _ => return Err("schemaVersion must be 2 (run layout.py first if input is a spec)".to_string()),
    }

    let _id = require_str(root, "id", "root")?;
    let title = require_str(root, "title", "root")?.to_string();

    if let Some(JsonVal::Str(p)) = root.get("platform") {
        if p != "desktop-web" && p != "mobile" {
            return Err("platform must be desktop-web or mobile".to_string());
        }
    }

    let graph = require_obj(root, "graph", "root")?;
    if require_num(graph, "width", "graph")? <= 0.0 || require_num(graph, "height", "graph")? <= 0.0 {
        return Err("invalid canvas size".to_string());
    }

    let main_nodes = match graph.get("nodes") {
        Some(JsonVal::Arr(a)) if !a.is_empty() => a,
        _ => return Err("a journey needs non-empty graph.nodes".to_string()),
    };

    let screens = require_obj(root, "screens", "root")?;
    let mut node_ids = BTreeSet::new();
    let mut all_nodes = main_nodes.clone();
    if let Some(JsonVal::Arr(branches)) = root.get("branches") {
        for b in branches {
            if let JsonVal::Obj(bm) = b {
                if let Some(JsonVal::Arr(bnodes)) = bm.get("nodes") {
                    all_nodes.extend(bnodes.iter().cloned());
                }
            }
        }
    }

    for n in &all_nodes {
        let nm = match n {
            JsonVal::Obj(m) => m,
            _ => return Err("node must be an object".to_string()),
        };
        let nid = require_str(nm, "id", "node")?;
        if !is_valid_node_id(nid) {
            return Err(format!("use CSS-safe node ID: {nid}"));
        }
        if !node_ids.insert(nid.to_string()) {
            return Err(format!("duplicate node ID: {nid}"));
        }
        let kind = require_str(nm, "kind", nid)?;
        if !matches!(kind, "screen" | "decision" | "text") {
            return Err(format!("{nid}: invalid kind `{kind}`"));
        }
        let _ = require_str(nm, "title", nid)?;
        if require_num(nm, "x", nid)? < 0.0 || require_num(nm, "y", nid)? < 0.0 {
            return Err(format!("{nid}: invalid position"));
        }
        if kind == "screen" {
            let sref = require_str(nm, "screen", nid)?;
            if !screens.contains_key(sref) {
                return Err(format!("{nid}: unknown screenshot `{sref}`"));
            }
        }
    }

    let mut asset_files = BTreeMap::new();
    for (skey, sval) in screens {
        let sm = match sval {
            JsonVal::Obj(m) => m,
            _ => return Err(format!("{skey}: screen must be an object")),
        };
        let variants = require_obj(sm, "variants", skey)?;
        if !variants.contains_key("light") || !variants.contains_key("dark") || variants.len() != 2 {
            return Err(format!("{skey}: light and dark captures are required"));
        }
        for theme in ["light", "dark"] {
            let vm = require_obj(variants, theme, skey)?;
            let src = require_str(vm, "src", &format!("{skey}/{theme}"))?;
            if !is_safe_asset_path(src) {
                return Err(format!("{skey}/{theme}: capture path must be inside assets/"));
            }
            let img_path = fs::canonicalize(base.join(src))
                .map_err(|_| format!("{skey}/{theme}: missing capture `{src}`"))?;
            if !img_path.starts_with(&base_canon) || !img_path.is_file() {
                return Err(format!("{skey}/{theme}: capture escapes journey directory"));
            }
            let ext = img_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
                return Err(format!("{skey}/{theme}: use raster screenshots"));
            }
            if require_num(vm, "width", &format!("{skey}/{theme}"))? <= 0.0
                || require_num(vm, "height", &format!("{skey}/{theme}"))? <= 0.0
            {
                return Err(format!("{skey}/{theme}: invalid image dimensions"));
            }
            let expected_sha = require_str(vm, "sha256", &format!("{skey}/{theme}"))?;
            let bytes = fs::read(&img_path)
                .map_err(|e| format!("{skey}/{theme}: failed to read capture: {e}"))?;
            let actual_sha = sha256_hex(&bytes);
            if actual_sha != expected_sha {
                return Err(format!("{skey}/{theme}: screenshot checksum mismatch"));
            }
            let prov = require_obj(vm, "provenance", &format!("{skey}/{theme}"))?;
            for pk in ["sourceRevision", "device", "runtime", "locale", "captureDate"] {
                let _ = require_str(prov, pk, &format!("{skey}/{theme}/provenance"))?;
            }
            match prov.get("fixture") {
                Some(JsonVal::Bool) => {}
                _ => return Err(format!("{skey}/{theme}: provenance.fixture must be boolean")),
            }
            let ptheme = require_str(prov, "theme", &format!("{skey}/{theme}/provenance"))?;
            if ptheme != theme {
                return Err(format!("{skey}/{theme}: provenance.theme must match `{theme}`"));
            }
            asset_files.insert(src.to_string(), img_path);
        }
    }

    Ok(ValidatedJourney {
        title,
        raw_json,
        asset_files,
        node_count: node_ids.len(),
        screen_count: screens.len(),
    })
}

pub fn find_runtime_dir(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        if p.join("journey.js").is_file() && p.join("journey.css").is_file() && p.join(FONT_FILE).is_file() {
            return Ok(p.to_path_buf());
        }
        return Err(format!("runtime dir missing journey.js/journey.css/{FONT_FILE}: {}", p.display()));
    }

    let mut candidates = vec![
        PathBuf::from("skill/ui-journey-review/scripts"),
    ];
    if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
        let h = PathBuf::from(home);
        candidates.push(h.join(".config/skillshare/skills/ui-journey-review/scripts"));
        candidates.push(h.join(".agents/skills/ui-journey-review/scripts"));
        candidates.push(h.join(".claude/skills/ui-journey-review/scripts"));
    }

    for c in candidates {
        if c.join("journey.js").is_file() && c.join("journey.css").is_file() && c.join(FONT_FILE).is_file() {
            return Ok(c);
        }
    }
    Err("ui-journey-review runtime files (journey.js/journey.css/mona-sans.woff2) not found; pass --runtime-dir".to_string())
}

pub fn build_site(
    journey_path: &Path,
    output_dir: &Path,
    runtime_dir_opt: Option<&Path>,
) -> Result<(usize, usize), String> {
    let validated = validate_journey(journey_path)?;
    let runtime = find_runtime_dir(runtime_dir_opt)?;
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("failed to create output dir {}: {e}", output_dir.display()))?;

    for (rel_src, abs_src) in &validated.asset_files {
        let dest = output_dir.join(rel_src);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create asset dir {}: {e}", parent.display()))?;
        }
        if fs::canonicalize(&dest).ok().as_ref() != Some(abs_src) {
            fs::copy(abs_src, &dest)
                .map_err(|e| format!("failed to copy asset {rel_src}: {e}"))?;
        }
    }

    fs::copy(runtime.join(FONT_FILE), output_dir.join(FONT_FILE))
        .map_err(|e| format!("failed to copy {FONT_FILE}: {e}"))?;
    let font_hash = &sha256_hex(&fs::read(output_dir.join(FONT_FILE)).unwrap_or_default())[..12];
    let font_href = format!("{FONT_FILE}?v={font_hash}");

    let css = fs::read_to_string(runtime.join("journey.css"))
        .map_err(|e| format!("failed to read journey.css: {e}"))?
        .replace(&format!("url(\"{FONT_FILE}\")"), &format!("url(\"{font_href}\")"));
    fs::write(output_dir.join("journey.css"), &css)
        .map_err(|e| format!("failed to write journey.css: {e}"))?;
    let css_hash = &sha256_hex(css.as_bytes())[..12];

    let js = fs::read_to_string(runtime.join("journey.js"))
        .map_err(|e| format!("failed to read journey.js: {e}"))?;
    fs::write(output_dir.join("journey.js"), &js)
        .map_err(|e| format!("failed to write journey.js: {e}"))?;
    let js_hash = &sha256_hex(js.as_bytes())[..12];

    let data_js = format!("window.JOURNEY = {};\n", validated.raw_json.trim());
    fs::write(output_dir.join("journey-data.js"), &data_js)
        .map_err(|e| format!("failed to write journey-data.js: {e}"))?;
    let data_hash = &sha256_hex(data_js.as_bytes())[..12];

    let escaped_title = escape_html(&validated.title);
    let html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
<title>{escaped_title}</title>\n\
<link rel=\"icon\" href=\"data:,\">\n\
<script data-theme-init=\"\">(function(){{try{{var t=localStorage.getItem('journey-theme')==='dark'?'dark':'light';document.documentElement.dataset.theme=t;}}catch(e){{}}}})();</script>\n\
<link rel=\"preload\" href=\"{font_href}\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
<link rel=\"stylesheet\" href=\"journey.css?v={css_hash}\">\n\
<script src=\"journey-data.js?v={data_hash}\" defer></script>\n\
<script src=\"journey.js?v={js_hash}\" defer></script>\n\
</head>\n<body>\n\
<main id=\"journey\" class=\"is-loading\">\
<div class=\"journey-loader\" role=\"status\" aria-live=\"polite\">\
<header class=\"journey-header\"><div class=\"journey-title\">\
<p class=\"loader-label\">Loading journey...</p><span class=\"loader-progress\">0%</span>\
</div></header></div></main>\n\
<noscript>Enable JavaScript to view this journey</noscript>\n\
</body>\n</html>\n"
    );
    fs::write(output_dir.join("index.html"), html)
        .map_err(|e| format!("failed to write index.html: {e}"))?;

    let manifest = format!(
        "{{\"title\":{},\"nodes\":{},\"screens\":{},\"assets\":{},\"builder\":\"adlc-gate\"}}",
        quote(&validated.title),
        validated.node_count,
        validated.screen_count,
        validated.asset_files.len()
    );
    fs::write(output_dir.join("manifest.json"), manifest)
        .map_err(|e| format!("failed to write manifest.json: {e}"))?;

    Ok((validated.node_count, validated.screen_count))
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
