//! Pure cores ported from `cli/src/cli/commands/show.js`
//! (`parseArgs`, `inspect` record normalisation, `printRecord`
//! text shaping); per-tool config reads (`tool.show()`) stay JS.
//! `mask_key` here mirrors `connect.js:90`
//! (`cli-utils` ports the shared display helper; the CLI's
//! `…`-joined variant is pinned by `show.js` tests).

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `maskKey` (`connect.js:90-93`): falsy or <12 chars → `"****"`,
/// else `first6…last4` (U+2026 between).
pub fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if key.is_empty() || chars.len() < 12 {
        return "****".to_string();
    }
    let first: String = chars[..6].iter().collect();
    let last: String = chars[chars.len() - 4..].iter().collect();
    format!("{first}\u{2026}{last}")
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Parsed CLI options (`show.js:29-43`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShowOpts {
    pub tools: Vec<String>,
    pub json: bool,
    pub help: bool,
}

/// `parseArgs` (`show.js:29-43`): `--tools <list>` splits on commas,
/// `--json`/`-h`/`--help` flags, bare args are tool names, any
/// other `-x` throws `Unknown option: {x}`, trailing `--tools`
/// throws `Missing value for --tools`.
pub fn parse_args(argv: &[String]) -> Result<ShowOpts, String> {
    let mut opts = ShowOpts { tools: Vec::new(), json: false, help: false };
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        if a == "--tools" {
            i += 1;
            let v = argv.get(i).ok_or_else(|| "Missing value for --tools".to_string())?;
            for piece in v.split(',') { opts.tools.push(piece.to_string()); }
        } else if a == "--json" {
            opts.json = true;
        } else if a == "-h" || a == "--help" {
            opts.help = true;
        } else if !a.starts_with('-') {
            opts.tools.push(a.clone());
        } else {
            return Err(format!("Unknown option: {a}"));
        }
        i += 1;
    }
    Ok(opts)
}

/// `inspect` record normalisation (`show.js:46-60`) over an
/// already-read `show()` result: `configured` from baseUrl/apiKey/
/// models, key masked, `active` only when boolean. `show_result`
/// is `Err(message)` when the tool read threw.
pub fn inspect_record(id: &str, name: &str, files: &[String], show_result: &Result<Value, String>) -> Value {
    let mut record = Map::new();
    record.insert("id".into(), json!(id));
    record.insert("name".into(), json!(name));
    record.insert("files".into(), json!(files));
    match show_result {
        Err(e) => { record.insert("error".into(), json!(e)); }
        Ok(s) => {
            let models = s.get("models").filter(|m| m.is_object()).cloned().unwrap_or_else(|| json!({}));
            let configured = truthy(s.get("baseUrl")) || truthy(s.get("apiKey"))
                || models.as_object().is_some_and(|o| !o.is_empty());
            record.insert("configured".into(), Value::Bool(configured));
            record.insert("baseUrl".into(), s.get("baseUrl").cloned().filter(|v| truthy(Some(v))).unwrap_or(Value::Null));
            record.insert("apiKey".into(), match s.get("apiKey") {
                Some(v) if truthy(Some(v)) => json!(mask_key(&stringify(v))),
                _ => Value::Null,
            });
            record.insert("models".into(), models);
            if let Some(Value::Bool(b)) = s.get("active") {
                record.insert("active".into(), Value::Bool(*b));
            }
        }
    }
    Value::Object(record)
}

fn stringify(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// `printRecord` text (`show.js:62-83`): returns the exact lines
/// the JS prints (without trailing newlines).
pub fn print_record(r: &Value) -> Vec<String> {
    let name = r.get("name").and_then(Value::as_str).unwrap_or("");
    if let Some(e) = r.get("error").and_then(Value::as_str) {
        return vec![format!("\u{274c} {name}: {e}")];
    }
    let files: Vec<String> = r.get("files").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    if r.get("configured") != Some(&Value::Bool(true)) {
        return vec![format!("\u{2022} {name}: not configured for 9router ({})", files.first().cloned().unwrap_or_default())];
    }
    let mut lines = Vec::new();
    let inactive = if r.get("active") == Some(&Value::Bool(false)) {
        "  \u{1b}[33m(9router present but not the active provider)\u{1b}[0m"
    } else { "" };
    lines.push(format!("\u{2705} {name}{inactive}"));
    lines.push(format!("   File:     {}", files.join(", ")));
    lines.push(format!("   Base URL: {}", str_field(r, "baseUrl")));
    lines.push(format!("   API key:  {}", str_field(r, "apiKey")));
    let models = r.get("models").and_then(Value::as_object);
    match models {
        Some(m) if !m.is_empty() => {
            let width = m.keys().map(|k| k.chars().count()).max().unwrap_or(0);
            lines.push("   Models:".to_string());
            for (k, v) in m {
                lines.push(format!("     {:<width$}  {}", k, stringify(v), width = width));
            }
        }
        _ => lines.push("   Models:   (none set \u{2014} the tool's own default applies)".to_string()),
    }
    lines
}

fn str_field(r: &Value, key: &str) -> String {
    match r.get(key) {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        _ => "(none)".to_string(),
    }
}

/// Exit code (`show.js:98`): 1 when any record errored.
pub fn has_error(records: &[Value]) -> bool {
    records.iter().any(|r| r.get("error").is_some_and(truthy_wrap))
}

fn truthy_wrap(v: &Value) -> bool {
    truthy(Some(v))
}

/// `run` — IO (tool reads + stdout); stays JS.
pub async fn run(argv: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&argv, &mut *stdout);
    Err("js_only: run stays in JS (tool config IO)".to_string())
}
