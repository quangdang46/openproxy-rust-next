//! The Rust port of `open-sse/executors/deepseek-web.js`.
//!
//! `extractUserToken` / `messagesToPrompt` — pure helpers.
//! `DeepSeekWebExecutor` (Playwright/browser session, SSE) and
//! `acquireAccessToken` (fetch + module tokenCache) stay JS-side
//! (see `js_only` in rust-anything.json).

#![forbid(unsafe_code)]

use serde_json::Value;

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if o.len() == 1 && o.contains_key("$num") {
                let n = o
                    .get("$num")
                    .and_then(|x| x.as_str())
                    .map(|s| match s {
                        "NaN" => f64::NAN,
                        "Infinity" => f64::INFINITY,
                        "-Infinity" => f64::NEG_INFINITY,
                        "-0" => -0.0,
                        _ => s.parse::<f64>().unwrap_or(f64::NAN),
                    })
                    .unwrap_or(f64::NAN);
                n != 0.0 && !n.is_nan()
            } else {
                true
            }
        }
    }
}

/// JS `typeof v === "string"` — plain strings and `$utf16` markers both count.
fn js_is_string(v: &Value) -> bool {
    matches!(v, Value::String(_)) || crate::js::string_units(v).is_some()
}

/// String content of a JS string value (plain or `$utf16` marker), lossy.
fn string_text(v: &Value) -> Option<String> {
    if let Some(units) = crate::js::string_units(v) {
        return Some(String::from_utf16_lossy(&units));
    }
    if let Value::String(s) = v {
        return Some(s.clone());
    }
    None
}

/// JS `ToString(v)` for the `String(x)` / template / join coercions used here.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::String(_) => string_text(v).unwrap_or_default(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if o.contains_key("$num") {
                    let n = o
                        .get("$num")
                        .and_then(|x| x.as_str())
                        .map(|s| match s {
                            "NaN" => f64::NAN,
                            "Infinity" => f64::INFINITY,
                            "-Infinity" => f64::NEG_INFINITY,
                            "-0" => -0.0,
                            _ => s.parse::<f64>().unwrap_or(f64::NAN),
                        })
                        .unwrap_or(f64::NAN);
                    return crate::js::number_to_string(n);
                }
                if let Some(units) = crate::js::string_units(v) {
                    return String::from_utf16_lossy(&units);
                }
                for (k, tag) in [
                    ("$map", "[object Map]"),
                    ("$set", "[object Set]"),
                    ("$date", "[object Date]"),
                    ("$bytes", "[object Uint8Array]"),
                    ("$buffer", "[object Uint8Array]"),
                ] {
                    if o.contains_key(k) {
                        return tag.to_string();
                    }
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// `obj[key]` on a plain JSON object; `undefined` for non-objects/missing.
fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(o) if !is_undef(obj) => o.get(key),
        _ => None,
    }
}

/// `extractUserToken` (`open-sse/executors/deepseek-web.js:68`).
pub fn extract_user_token(credentials: serde_json::Value) -> Result<serde_json::Value, String> {
    // credentials?.apiKey || credentials?.accessToken
    let api_key = prop(&credentials, "apiKey");
    let access_token = prop(&credentials, "accessToken");
    let raw = match api_key {
        Some(v) if js_truthy(v) => v,
        _ => match access_token {
            Some(v) if js_truthy(v) => v,
            _ => return Ok(Value::Null),
        },
    };
    if !js_is_string(raw) {
        return Ok(Value::Null);
    }
    let raw_text = string_text(raw).unwrap_or_default();
    // raw.length === 0 → null (UTF-16 length)
    let units_len = crate::js::string_units(raw).map(|u| u.len()).unwrap_or(0);
    if units_len == 0 {
        return Ok(Value::Null);
    }
    // Handle JSON-wrapped tokens: {"value":"..."}
    if let Ok(parsed) = serde_json::from_str::<Value>(&raw_text) {
        if let Some(v) = prop(&parsed, "value") {
            if js_is_string(v) {
                return Ok(v.clone());
            }
        }
    }
    // Return the original string value (preserves $utf16 markers).
    Ok(raw.clone())
}

/// `extractMessageText` (`deepseek-web.js:485`, private helper).
fn extract_message_text(content: &Value) -> Result<String, String> {
    if let Value::Array(items) = content {
        let mut parts: Vec<String> = Vec::new();
        for item in items {
            // item.type === "text" — null/undefined items throw in JS.
            if is_undef(item) || matches!(item, Value::Null) {
                let kind = if is_undef(item) { "undefined" } else { "null" };
                return Err(format!(
                    "TypeError: Cannot read properties of {kind} (reading 'type')"
                ));
            }
            if prop(item, "type").and_then(|t| string_text(t)).as_deref() == Some("text") {
                // .map(item => item.text).join("\n") — join applies ToString,
                // with null/undefined → "".
                let t = prop(item, "text");
                parts.push(match t {
                    Some(v) if !is_undef(v) && !matches!(v, Value::Null) => js_to_string(v),
                    _ => String::new(),
                });
            }
        }
        return Ok(parts.join("\n"));
    }
    // String(content || "")
    if !js_truthy(content) {
        return Ok(String::new());
    }
    Ok(js_to_string(content))
}

/// JS `String.prototype.trim` — Unicode White_Space plus U+FEFF (ZWNBSP is in
/// the ECMAScript WhiteSpace production but not Unicode White_Space).
fn js_trim(s: &str) -> String {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
        .to_string()
}

/// SameValueZero for Map keys (numbers compare by f64 value).
fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| same_value_zero(p, q))
        }
        (Value::Object(_), Value::Object(_)) => false, // identity lost over JSON
        _ => false,
    }
}

/// `messagesToPrompt` (`open-sse/executors/deepseek-web.js:513`).
pub fn messages_to_prompt(
    messages: serde_json::Value,
    history_window: Option<f64>,
) -> Result<serde_json::Value, String> {
    // messages.length === 0 → "". For non-array iterables (strings) JS still
    // iterates; non-iterables throw `messages is not iterable`.
    let items: Vec<Value> = match &messages {
        Value::Array(a) => {
            if a.is_empty() {
                return Ok(Value::String(String::new()));
            }
            a.clone()
        }
        Value::String(_) => {
            // for..of over a string yields one-char strings.
            string_text(&messages)
                .unwrap_or_default()
                .chars()
                .map(|c| Value::String(c.to_string()))
                .collect()
        }
        _ => return Err("TypeError: messages is not iterable".to_string()),
    };
    if items.is_empty() {
        return Ok(Value::String(String::new()));
    }

    let mut system_parts: Vec<String> = Vec::new();
    // conversation entries: (role, text)
    let mut conversation: Vec<(String, String)> = Vec::new();
    let mut call_name_by_id: Vec<(Value, String)> = Vec::new();
    let mut last_user_content = String::new();

    for m in &items {
        // extractMessageText(m.content) — m.content throws on null/undefined.
        if is_undef(m) || matches!(m, Value::Null) {
            let kind = if is_undef(m) { "undefined" } else { "null" };
            return Err(format!(
                "TypeError: Cannot read properties of {kind} (reading 'content')"
            ));
        }
        let content = prop(m, "content").cloned().unwrap_or(Value::Null);
        let text = js_trim(&extract_message_text(&content)?);
        let role = prop(m, "role").and_then(|r| string_text(r));

        match role.as_deref() {
            Some("system") => {
                if !text.is_empty() {
                    system_parts.push(text);
                }
            }
            Some("user") | Some("assistant") => {
                if !text.is_empty() {
                    conversation.push((role.clone().unwrap_or_default(), text.clone()));
                }
                if role.as_deref() == Some("user") {
                    last_user_content = text.clone();
                }
                let tool_calls = prop(m, "tool_calls");
                if let Some(Value::Array(calls)) = tool_calls {
                    for c in calls {
                        let cid = prop(c, "id");
                        let fname = prop(c, "function").and_then(|f| prop(f, "name"));
                        if let (Some(id), Some(name)) = (cid, fname) {
                            if js_truthy(id) && js_is_string(name) {
                                let name_text = string_text(name).unwrap_or_default();
                                // Map.set — overwrite existing key.
                                if let Some(entry) =
                                    call_name_by_id.iter_mut().find(|(k, _)| same_value_zero(k, id))
                                {
                                    entry.1 = name_text;
                                } else {
                                    call_name_by_id.push((id.clone(), name_text));
                                }
                            }
                        }
                    }
                }
            }
            Some("tool") => {
                if !text.is_empty() {
                    // (m.tool_call_id && callNameById.get(m.tool_call_id)) || m.name || "tool"
                    let tcid = prop(m, "tool_call_id");
                    let mut name: Option<String> = None;
                    if let Some(id) = tcid {
                        if js_truthy(id) {
                            name = call_name_by_id
                                .iter()
                                .find(|(k, _)| same_value_zero(k, id))
                                .map(|(_, v)| v.clone());
                        }
                    }
                    if name.is_none() {
                        name = prop(m, "name")
                            .filter(|v| js_truthy(v))
                            .map(js_to_string);
                    }
                    let name = name.unwrap_or_else(|| "tool".to_string());
                    conversation.push(("tool".to_string(), format!("({name}) {text}")));
                }
            }
            _ => {}
        }
    }

    let mut parts: Vec<String> = Vec::new();
    if !system_parts.is_empty() {
        parts.push(system_parts.join("\n\n"));
    }

    let hw = history_window.unwrap_or(0.0);
    let effective_window = if hw > 0.0 {
        hw
    } else if conversation.len() > 1 {
        20.0
    } else {
        0.0
    };

    if effective_window > 0.0 && conversation.len() > 1 {
        // conversation.slice(-effectiveWindow): ToIntegerOrInfinity truncates
        // toward zero; a fractional window in (0,1) truncates to -0 which JS
        // treats as +0 → the whole array.
        let k = -(effective_window.trunc());
        let len = conversation.len() as i64;
        let start = if k < 0.0 {
            (len + k as i64).max(0)
        } else {
            (k as i64).min(len)
        };
        let recent = &conversation[start.max(0) as usize..];
        let transcript = recent
            .iter()
            .map(|(role, text)| {
                if role == "assistant" {
                    format!("Assistant: {text}")
                } else if role == "tool" {
                    format!("Tool result {text}")
                } else {
                    format!("User: {text}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        parts.push(transcript);
    } else if !last_user_content.is_empty() {
        parts.push(last_user_content);
    }

    let joined = parts.join("\n\n");
    // .replace(/!\[.*?\]\(.*?\)/g, "") — `.` excludes \n \r \u2028 \u2029.
    let re = regex::Regex::new(r"!\[[^\n\r\u{2028}\u{2029}]*?\]\([^\n\r\u{2028}\u{2029}]*?\)")
        .map_err(|e| e.to_string())?;
    Ok(Value::String(re.replace_all(&joined, "").to_string()))
}

/// Port of `acquireAccessToken` — js_only: fetch() + module tokenCache.
pub async fn acquire_access_token(
    user_token: serde_json::Value,
    signal: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&user_token, &signal, &log);
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}
