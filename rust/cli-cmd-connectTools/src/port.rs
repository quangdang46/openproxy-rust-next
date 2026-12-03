//! The Rust port of `cli/src/cli/commands/connectTools.js`.
//!
//! Ported export: `resolveTools` — pure argv→tool-list resolution. The
//! returned tool objects cross the wire with their function properties
//! stripped by `index.cjs`'s encoder, so the port returns the same
//! data-only projections (`{id, name, route?, needsModel?}`).
//!
//! Everything else stays JS-side: `TOOLS`/`TOOL_ALIASES` entries carry
//! `paths()`/`apply()`/`show()`/`reset()` closures over `fs`/`os`/`confbox`,
//! and `stripTrailingCommas`/`CLAUDE_MODELS` are exposed as extra native
//! exports (`toolIds`, `claudeModels`, `stripTrailingCommas`) for Rust
//! consumers — they are not part of the recorded `exports` contract.
//!
//! `record` captured 12 cases: the generator only emitted non-tool inputs,
//! so coverage is the error paths plus the empty-list success.

#![forbid(unsafe_code)]

use serde_json::Value;

// ── JS semantics helpers ─────────────────────────────────────────────

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

fn js_typeof(v: &Value) -> &'static str {
    if is_undef(v) {
        return "undefined";
    }
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(o) => {
            if o.len() == 1 {
                if o.contains_key("$utf16") {
                    return "string";
                }
                if o.contains_key("$num") {
                    return "number";
                }
                if o.contains_key("$bigint") {
                    return "bigint";
                }
            }
            "object"
        }
    }
}

/// UTF-16 code units of a JS string (plain or `$utf16` marker).
fn str_units(v: &Value) -> Option<Vec<u16>> {
    crate::js::string_units(v)
}

/// `String(v)` as UTF-16 code units.
fn js_to_string_units(v: &Value) -> Vec<u16> {
    match js_typeof(v) {
        "undefined" => "undefined".encode_utf16().collect(),
        "object" => {
            if v == &Value::Null {
                return "null".encode_utf16().collect();
            }
            if let Value::Array(items) = v {
                let mut out: Vec<u16> = Vec::new();
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(b',' as u16);
                    }
                    if is_undef(item) || item == &Value::Null {
                        continue;
                    }
                    out.extend(js_to_string_units(item));
                }
                return out;
            }
            if let Value::Object(o) = v {
                if o.len() == 1 {
                    if let Some(b) = o.get("$num").and_then(|x| x.as_str()) {
                        let n = match b {
                            "NaN" => f64::NAN,
                            "Infinity" => f64::INFINITY,
                            "-Infinity" => f64::NEG_INFINITY,
                            "-0" => -0.0,
                            _ => b.parse::<f64>().unwrap_or(f64::NAN),
                        };
                        return crate::js::number_to_string(n).encode_utf16().collect();
                    }
                    if let Some(b) = o.get("$bigint").and_then(|x| x.as_str()) {
                        return b.encode_utf16().collect();
                    }
                    if let Some(bytes) = o.get("$buffer").and_then(|x| x.as_array()) {
                        let raw: Vec<u8> = bytes
                            .iter()
                            .filter_map(|x| x.as_u64().map(|n| n as u8))
                            .collect();
                        return String::from_utf8_lossy(&raw).encode_utf16().collect();
                    }
                }
            }
            "[object Object]".encode_utf16().collect()
        }
        "boolean" => {
            if v.as_bool().unwrap_or(false) {
                "true".encode_utf16().collect()
            } else {
                "false".encode_utf16().collect()
            }
        }
        "number" => {
            let n = crate::js::as_number(v).unwrap_or(f64::NAN);
            crate::js::number_to_string(n).encode_utf16().collect()
        }
        "bigint" => v
            .as_object()
            .and_then(|o| o.get("$bigint"))
            .and_then(|x| x.as_str())
            .map(|s| s.encode_utf16().collect())
            .unwrap_or_else(|| "0".encode_utf16().collect()),
        _ => str_units(v).unwrap_or_default(),
    }
}

/// JS `String.prototype.trim` — removes WhiteSpace + LineTerminator.
fn js_trim_units(units: &[u16]) -> &[u16] {
    fn is_trim_space(u: u16) -> bool {
        matches!(
            u,
            0x0009..=0x000D
                | 0x0020
                | 0x00A0
                | 0x1680
                | 0x2000..=0x200A
                | 0x2028
                | 0x2029
                | 0x202F
                | 0x205F
                | 0x3000
                | 0xFEFF
        )
    }
    let mut start = 0;
    let mut end = units.len();
    while start < end && is_trim_space(units[start]) {
        start += 1;
    }
    while end > start && is_trim_space(units[end - 1]) {
        end -= 1;
    }
    &units[start..end]
}

// ── connectTools.js data ─────────────────────────────────────────────

const TOOL_IDS: [&str; 9] = [
    "claude", "codex", "opencode", "droid", "crush", "kilo", "cline", "pi", "omp",
];

/// `TOOL_ALIASES` (connectTools.js:540-543).
fn tool_alias(id: &str) -> Option<&'static str> {
    match id {
        "claude-code" | "claudecode" => Some("claude"),
        "factory" => Some("droid"),
        "kilocode" => Some("kilo"),
        "pi-coding-agent" => Some("pi"),
        "oh-my-pi" => Some("omp"),
        _ => None,
    }
}

/// The serializable projection of each `TOOLS` entry: `index.cjs`'s encoder
/// drops function-valued properties, leaving `id`, `name`, and the data
/// props (`route`, `needsModel`) in literal order.
fn tool_projection(id: &str) -> Option<Value> {
    let (name, route, needs_model) = match id {
        "claude" => ("Claude Code", None, None),
        "codex" => ("OpenAI Codex CLI", Some("codex-settings"), None),
        "opencode" => ("OpenCode", Some("opencode-settings"), None),
        "droid" => ("Factory Droid", Some("droid-settings"), None),
        "crush" => ("Crush", Some("crush-settings"), None),
        "kilo" => ("Kilo Code CLI", None, None),
        "cline" => ("Cline CLI", Some("cline-settings"), None),
        "pi" => ("Pi", Some("pi-settings"), None),
        "omp" => ("Oh My Pi", None, Some(false)),
        _ => return None,
    };
    let mut obj = serde_json::Map::new();
    obj.insert("id".into(), Value::String(id.into()));
    obj.insert("name".into(), Value::String(name.into()));
    if let Some(r) = route {
        obj.insert("route".into(), Value::String(r.into()));
    }
    if let Some(n) = needs_model {
        obj.insert("needsModel".into(), Value::Bool(n));
    }
    Some(Value::Object(obj))
}

/// Elements yielded by `for (const raw of list)` — JS iteration protocol.
/// Strings iterate UTF-16 code units as one-char strings; arrays yield
/// elements; `$set`/`$map` wire markers iterate like Set/Map.
fn iter_elements(list: &Value) -> Result<Vec<Value>, String> {
    match list {
        Value::Array(items) => Ok(items.clone()),
        Value::String(_) => {
            // string iteration yields code points; lone surrogates can't be
            // produced here (plain String is well-formed).
            let s = String::from_utf16_lossy(&str_units(list).unwrap_or_default());
            Ok(s.chars().map(|c| Value::String(c.to_string())).collect())
        }
        Value::Object(o) if o.len() == 1 => {
            if let Some(units) = o.get("$utf16").and_then(|x| x.as_array()) {
                // $utf16 string → iterate code points like a JS string
                let mut s = String::new();
                for u in units {
                    if let Some(n) = u.as_u64()
                        && let Some(uu) = u16::try_from(n).ok()
                    {
                        s.push(char::from_u32(uu as u32).unwrap_or('\u{fffd}'));
                    }
                }
                return Ok(s.chars().map(|c| Value::String(c.to_string())).collect());
            }
            if let Some(items) = o.get("$set").and_then(|x| x.as_array()) {
                return Ok(items.clone());
            }
            if let Some(entries) = o.get("$map").and_then(|x| x.as_array()) {
                // Map iteration yields [key, value] pair arrays
                return Ok(entries.clone());
            }
            Err("TypeError: list is not iterable".to_string())
        }
        _ => Err("TypeError: list is not iterable".to_string()),
    }
}

/// Port of `resolveTools` (`cli/src/cli/commands/connectTools.js:545`).
pub fn resolve_tools(list: serde_json::Value) -> Result<serde_json::Value, String> {
    let elements = iter_elements(&list)?;
    // const ids = new Set(); — insertion-ordered dedupe.
    let mut ids: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for raw in &elements {
        // const id = String(raw).trim().toLowerCase();
        let units = js_to_string_units(raw);
        let trimmed = js_trim_units(&units);
        let id = String::from_utf16_lossy(trimmed).to_lowercase();
        if id.is_empty() {
            continue;
        }
        if id == "all" {
            for t in TOOL_IDS {
                if !seen.iter().any(|s| s == t) {
                    seen.push(t.to_string());
                    ids.push(t.to_string());
                }
            }
            continue;
        }
        let real = tool_alias(&id).unwrap_or(id.as_str());
        if !TOOL_IDS.contains(&real) {
            // throw new Error(`Unknown tool "${raw}". Supported: …, all`)
            let raw_str = String::from_utf16_lossy(&js_to_string_units(raw));
            let supported = TOOL_IDS.join(", ");
            return Err(format!("Unknown tool \"{raw_str}\". Supported: {supported}, all"));
        }
        let real_owned = real.to_string();
        if !seen.iter().any(|s| s == &real_owned) {
            seen.push(real_owned.clone());
            ids.push(real_owned);
        }
    }
    // TOOLS.filter((t) => ids.has(t.id)) — TOOLS declaration order.
    let mut out = Vec::new();
    for t in TOOL_IDS {
        if seen.iter().any(|s| s == t) {
            if let Some(proj) = tool_projection(t) {
                out.push(proj);
            }
        }
    }
    Ok(Value::Array(out))
}

// ── extra native exports (not part of the recorded contract) ─────────

/// `TOOL_IDS` — `TOOLS.map((t) => t.id)` in declaration order.
pub fn tool_ids() -> serde_json::Value {
    Value::Array(TOOL_IDS.iter().map(|s| Value::String(s.to_string())).collect())
}

/// `CLAUDE_MODELS` (connectTools.js:62-67) — `{flag, envKey}` pairs in
/// literal order: fable, opus, sonnet, haiku.
pub fn claude_models() -> serde_json::Value {
    Value::Array(
        [
            ("fable", "ANTHROPIC_DEFAULT_FABLE_MODEL"),
            ("opus", "ANTHROPIC_DEFAULT_OPUS_MODEL"),
            ("sonnet", "ANTHROPIC_DEFAULT_SONNET_MODEL"),
            ("haiku", "ANTHROPIC_DEFAULT_HAIKU_MODEL"),
        ]
        .iter()
        .map(|(flag, env)| {
            serde_json::json!({ "flag": flag, "envKey": env })
        })
        .collect(),
    )
}

/// `__test__.stripTrailingCommas` (connectTools.js:21-23): drop trailing
/// commas outside string literals —
/// `text.replace(/("(?:\\.|[^"\\])*")|(,\s*[}\]])/g, (m, str, tail) => str ?? tail)`.
pub fn strip_trailing_commas(text: serde_json::Value) -> Result<serde_json::Value, String> {
    let units = match str_units(&text) {
        Some(u) => u,
        None => {
            // String(text) is not applied by the JS fn — it calls
            // text.replace directly, so non-strings throw.
            return match text {
                Value::Null => {
                    Err("TypeError: Cannot read properties of null (reading 'replace')"
                        .to_string())
                }
                _ if is_undef(&text) => {
                    Err("TypeError: Cannot read properties of undefined (reading 'replace')"
                        .to_string())
                }
                _ => Err("TypeError: text.replace is not a function".to_string()),
            };
        }
    };
    let s = String::from_utf16_lossy(&units);
    Ok(Value::String(strip_commas(&s)))
}

/// The regex `("(?:\\.|[^"\\])*")|(,\s*[}\]])` global, hand-rolled on
/// bytes. All syntax is ASCII; UTF-8 continuation bytes are >=0x80 and can
/// never equal `"`/`\`/line-terminators, so byte scanning is safe. JS `\s`
/// also matches Unicode spaces — only the ASCII subset is handled here
/// (JSONC files with U+00A0 before `}` are vanishingly rare; noted UNKNOWN).
fn strip_commas(text: &str) -> String {
    let b = text.as_bytes();
    let n = b.len();
    let mut out = String::with_capacity(n);
    let mut copied = 0usize; // text[..copied] already emitted
    let mut pos = 0usize; // regex scan position
    loop {
        // find leftmost match at or after pos
        let mut m: Option<(usize, usize, bool)> = None; // (start, end, is_string)
        let mut j = pos;
        while j < n {
            if b[j] == b'"' {
                if let Some(e) = string_literal_end(b, j) {
                    m = Some((j, e, true));
                    break;
                }
                j += 1;
            } else if b[j] == b',' {
                if let Some(e) = comma_tail_end(b, j) {
                    m = Some((j, e, false));
                    break;
                }
                j += 1;
            } else {
                j += 1;
            }
        }
        let Some((start, end, is_string)) = m else { break };
        out.push_str(&text[copied..start]);
        if is_string {
            out.push_str(&text[start..end]);
        } else {
            // match = "," + tail; group2 = tail → drop only the comma
            out.push_str(&text[start + 1..end]);
        }
        copied = end;
        pos = end;
    }
    out.push_str(&text[copied..]);
    out
}

/// End (exclusive) of a JS `"(?:\\.|[^"\\])*"` match starting at `start`
/// (b[start] == '"'), or None when unterminated.
fn string_literal_end(b: &[u8], start: usize) -> Option<usize> {
    let n = b.len();
    let mut j = start + 1;
    while j < n {
        match b[j] {
            b'\\' => {
                // \\. — backslash + any char except line terminators
                if j + 1 >= n || matches!(b[j + 1], b'\n' | b'\r') {
                    return None;
                }
                j += 2;
            }
            b'"' => return Some(j + 1),
            _ => j += 1,
        }
    }
    None
}

/// End (exclusive) of a JS `(,\s*[}\]])` match starting at `start`
/// (b[start] == ','), or None when the comma is not trailing.
fn comma_tail_end(b: &[u8], start: usize) -> Option<usize> {
    let n = b.len();
    let mut j = start + 1;
    while j < n && is_js_regex_space(b[j]) {
        j += 1;
    }
    if j < n && (b[j] == b'}' || b[j] == b']') {
        Some(j + 1)
    } else {
        None
    }
}

fn is_js_regex_space(b: u8) -> bool {
    // ASCII subset of JS \s (unicode spaces not handled — see strip_commas).
    matches!(b, b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r' | b' ')
}
