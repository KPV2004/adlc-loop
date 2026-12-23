#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub pattern: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub name: String,
    pub status: &'static str, // "pass" | "fail" | "skipped" | "error"
    pub detail: String,
    pub findings: Vec<Finding>,
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

pub fn quote(s: &str) -> String {
    format!("\"{}\"", escape(s))
}

impl Finding {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"file\":{},\"line\":{},\"pattern\":{},\"text\":{}}}",
            quote(&self.file),
            self.line,
            quote(&self.pattern),
            quote(&self.text)
        )
    }
}

impl CheckResult {
    pub fn to_json(&self) -> String {
        let findings_json = self
            .findings
            .iter()
            .map(Finding::to_json)
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"name\":{},\"status\":{},\"detail\":{},\"findings\":[{}]}}",
            quote(&self.name),
            quote(self.status),
            quote(&self.detail),
            findings_json
        )
    }
}

pub fn report_json(ok: bool, exit_code: i32, checks: &[CheckResult]) -> String {
    let checks_json = checks
        .iter()
        .map(CheckResult::to_json)
        .collect::<Vec<_>>()
        .join(",");
    let summary = format!(
        "{} passed, {} failed, {} skipped, {} error",
        checks.iter().filter(|c| c.status == "pass").count(),
        checks.iter().filter(|c| c.status == "fail").count(),
        checks.iter().filter(|c| c.status == "skipped").count(),
        checks.iter().filter(|c| c.status == "error").count(),
    );
    format!(
        "{{\"ok\":{},\"exit_code\":{},\"summary\":{},\"checks\":[{}]}}",
        ok,
        exit_code,
        quote(&summary),
        checks_json
    )
}
