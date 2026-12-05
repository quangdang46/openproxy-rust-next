//! DeepSeek-web executor helpers — `extractUserToken` and
//! `messagesToPrompt`.
//!
//! Real-Rust port of the pure helpers in
//! `open-sse/executors/deepseek-web.js`, migrated off the rust-anything
//! JS-semantics scaffold.
//!
//! API boundary:
//! - `extract_user_token(credentials: &Value) -> Option<String>` —
//!   `credentials?.apiKey || credentials?.accessToken`, truthy-string
//!   check, JSON-wrapped `{"value": "..."}` unwrap; `None` where JS
//!   returns `null`.
//! - `messages_to_prompt(messages: &Value, history_window: Option<f64>)
//!   -> Result<String, String>` — builds the prompt transcript; `Err`
//!   carries the JS error `.message` verbatim (no `TypeError:` prefix — V8 keeps the name on `err.name`).
//!
//! `DeepSeekWebExecutor` (Playwright/browser session, SSE) and
//! `acquireAccessToken` (fetch + module tokenCache) stay JS-side
//! (`js_only` in `rust-anything.json`).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (202 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`&Value` args keep wire markers** (`$utf16`, `$num`,
//!   `$undefined`, `$bytes`, `$map`, `$set`, `$date`, `$bigint`) so the
//!   recorded corpus replays verbatim; real callers pass plain JSON.
//! - **`messages_to_prompt` history_window** is `Option<f64>` (`None` →
//!   the JS `undefined` default → falsy → auto window of 20).
//! - **JS iteration of a string `messages` arg** yields code points
//!   (`chars()`), matching `for..of`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::Value;

fn is_undef(v: &Value) -> bool {
    is_undefined(v)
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
    matches!(v, Value::String(_)) || string_units(v).is_some()
}

/// String content of a JS string value (plain or `$utf16` marker), lossy.
fn string_text(v: &Value) -> Option<String> {
    if let Some(units) = string_units(v) {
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
                number_to_string(n.as_f64().unwrap_or(f64::NAN))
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
                    return number_to_string(n);
                }
                if let Some(units) = string_units(v) {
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
pub fn extract_user_token(credentials: &Value) -> Option<String> {
    // credentials?.apiKey || credentials?.accessToken
    let api_key = prop(credentials, "apiKey");
    let access_token = prop(credentials, "accessToken");
    let raw = match api_key {
        Some(v) if js_truthy(v) => v,
        _ => match access_token {
            Some(v) if js_truthy(v) => v,
            _ => return None,
        },
    };
    if !js_is_string(raw) {
        return None;
    }
    let raw_text = string_text(raw).unwrap_or_default();
    // raw.length === 0 → null (UTF-16 length)
    let units_len = string_units(raw).map(|u| u.len()).unwrap_or(0);
    if units_len == 0 {
        return None;
    }
    // Handle JSON-wrapped tokens: {"value":"..."}
    if let Ok(parsed) = serde_json::from_str::<Value>(&raw_text)
        && let Some(v) = prop(&parsed, "value")
        && js_is_string(v)
    {
        return string_text(v);
    }
    // Return the string content (lossy for lone surrogates).
    string_text(raw)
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
                    "Cannot read properties of {kind} (reading 'type')"
                ));
            }
            if prop(item, "type").and_then(string_text).as_deref() == Some("text") {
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
    messages: &Value,
    history_window: Option<f64>,
) -> Result<String, String> {
    // `messages.length` is read before iterating: `null`/`undefined`
    // throw a property-access TypeError; other non-iterables throw
    // `messages is not iterable`. Strings iterate code points.
    let items: Vec<Value> = match messages {
        Value::Null => {
            return Err("Cannot read properties of null (reading 'length')".to_string())
        }
        m if is_undefined(m) => {
            return Err(
                "Cannot read properties of undefined (reading 'length')".to_string(),
            )
        }
        Value::Array(a) => {
            if a.is_empty() {
                return Ok(String::new());
            }
            a.clone()
        }
        m if string_units(m).is_some() => {
            // for..of over a string yields one-char strings (code points).
            string_text(m)
                .unwrap_or_default()
                .chars()
                .map(|c| Value::String(c.to_string()))
                .collect()
        }
        _ => return Err("messages is not iterable".to_string()),
    };
    if items.is_empty() {
        return Ok(String::new());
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
                "Cannot read properties of {kind} (reading 'content')"
            ));
        }
        let content = prop(m, "content").cloned().unwrap_or(Value::Null);
        let text = js_trim(&extract_message_text(&content)?);
        let role = prop(m, "role").and_then(string_text);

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
                        if let (Some(id), Some(name)) = (cid, fname)
                            && js_truthy(id)
                            && js_is_string(name)
                        {
                            let name_text = string_text(name).unwrap_or_default();
                            // Map.set — overwrite existing key.
                            if let Some(entry) = call_name_by_id
                                .iter_mut()
                                .find(|(k, _)| same_value_zero(k, id))
                            {
                                entry.1 = name_text;
                            } else {
                                call_name_by_id.push((id.clone(), name_text));
                            }
                        }
                    }
                }
            }
            Some("tool") if !text.is_empty() => {
                // (m.tool_call_id && callNameById.get(m.tool_call_id)) || m.name || "tool"
                let tcid = prop(m, "tool_call_id");
                let mut name: Option<String> = None;
                if let Some(id) = tcid
                    && js_truthy(id)
                {
                    name = call_name_by_id
                        .iter()
                        .find(|(k, _)| same_value_zero(k, id))
                        .map(|(_, v)| v.clone());
                }
                if name.is_none() {
                    name = prop(m, "name").filter(|v| js_truthy(v)).map(js_to_string);
                }
                let name = name.unwrap_or_else(|| "tool".to_string());
                conversation.push(("tool".to_string(), format!("({name}) {text}")));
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
    Ok(re.replace_all(&joined, "").to_string())
}


// ---- wire-marker JS-semantics helpers (plain-JSON + recorded markers) -------

/// `{"$undefined":true}` — the JS `undefined` marker.
fn is_undefined(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

/// The UTF-16 code units of a string value, plain or `{"$utf16":[…]}`.
fn string_units(value: &Value) -> Option<Vec<u16>> {
    match value {
        Value::String(s) => Some(s.encode_utf16().collect()),
        Value::Object(o) if o.len() == 1 => o
            .get("$utf16")?
            .as_array()?
            .iter()
            .map(|u| u.as_u64().and_then(|u| u16::try_from(u).ok()))
            .collect(),
        _ => None,
    }
}

/// JS `Number.prototype.toString()` — copied from the scaffold's
/// `src/js.rs` (same implementation used across crates).
fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 9007199254740992.0 {
        return (x as i64).to_string();
    }
    let json = serde_json::to_string(&x).unwrap_or_default();
    let (sign, json) = match json.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", json.as_str()),
    };
    let (mantissa, exponent) = match json.find(['e', 'E']) {
        Some(i) => (&json[..i], json[i + 1..].parse::<i64>().unwrap_or(0)),
        None => (json, 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{int}{frac}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let n = int.len() as i64 - lead as i64 + exponent;
    let mut out = String::with_capacity(digits.len() + 8);
    out.push_str(sign);
    if k <= n && n <= 21 {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', (n - k) as usize));
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-n) as usize));
        out.push_str(digits);
    } else {
        let e = n - 1;
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.abs().to_string());
    }
    out
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
