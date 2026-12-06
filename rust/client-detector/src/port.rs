//! The Rust port of `open-sse/utils/clientDetector.js`.
//!
//! `detectClientTool`: UA/x-app/openai-intent/x-initiator/originator/body
//! heuristics → CLI tool id or null.
//! `isNativePassthrough`: NATIVE_PAIRS table lookup with JS property-key
//! coercion (incl. `__proto__`/`constructor` proto-member hits).

#![forbid(unsafe_code)]

use serde_json::Value;

// ---- JS semantics helpers ----

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if o.len() == 1 && o.contains_key("$num") {
                let n = o
                    .get("$num")
                    .and_then(|x| x.as_str())
                    .map(js_num)
                    .unwrap_or(f64::NAN);
                n != 0.0 && !n.is_nan()
            } else {
                true
            }
        }
    }
}

fn js_num(s: &str) -> f64 {
    let t = s.trim();
    match t.to_ascii_lowercase().as_str() {
        "nan" => f64::NAN,
        "infinity" | "+infinity" => f64::INFINITY,
        "-infinity" => f64::NEG_INFINITY,
        _ => t.parse::<f64>().unwrap_or(f64::NAN),
    }
}

/// JS string value (String primitives + $utf16 markers).
fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) => {
            js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u).to_string())
        }
        _ => None,
    }
}

/// `obj[key]` on a plain JSON object; undefined for non-objects/missing.
fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(o) if !is_undef(obj) => o.get(key),
        _ => None,
    }
}

/// `(v || "").toLowerCase()` — JS semantics incl. TypeError on truthy
/// non-strings. `expr` is the source text for V8's error message.
fn lower_or_empty(v: Option<&Value>, expr: &str) -> Result<String, String> {
    let empty = Value::String(String::new());
    let val = match v {
        Some(x) if js_truthy(x) => x,
        _ => &empty,
    };
    match as_str(val) {
        Some(s) => Ok(s.to_lowercase()),
        None => Err(format!(
            "TypeError: ({expr} || \"\").toLowerCase is not a function"
        )),
    }
}

/// JS `String(v)` for property-key coercion (ToPropertyKey → ToString).
fn to_key_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if js_bridge::js::is_undefined(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    to_key_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(n)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units).to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// Port of `detectClientTool` (`open-sse/utils/clientDetector.js:20`).
pub fn detect_client_tool(headers: Value, body: Value) -> Result<Value, String> {
    // JS default params apply only for undefined; null headers/body throw on access.
    let headers = if is_undef(&headers) {
        serde_json::json!({})
    } else {
        headers
    };
    let body = if is_undef(&body) {
        serde_json::json!({})
    } else {
        body
    };
    if matches!(headers, Value::Null) {
        return Err("TypeError: Cannot read properties of null (reading 'user-agent')".to_string());
    }
    if matches!(body, Value::Null) {
        // body.userAgent is read first in source order? No — headers are read
        // first (ua/xApp/...), body.userAgent check happens after header reads.
        // V8 evaluates headers reads before the body check.
    }

    let ua = lower_or_empty(prop(&headers, "user-agent"), "headers[\"user-agent\"]")?;
    let x_app = lower_or_empty(prop(&headers, "x-app"), "headers[\"x-app\"]")?;
    let openai_intent = lower_or_empty(
        prop(&headers, "openai-intent"),
        "headers[\"openai-intent\"]",
    )?;
    // headers["x-initiator"] || headers["X-Initiator"] — falsy → second
    let initiator_raw = match prop(&headers, "x-initiator") {
        Some(v) if js_truthy(v) => Some(v.clone()),
        _ => prop(&headers, "X-Initiator").cloned(),
    };
    let initiator = lower_or_empty(
        initiator_raw.as_ref(),
        "headers[\"x-initiator\"] || headers[\"X-Initiator\"]",
    )?;
    let originator = lower_or_empty(prop(&headers, "originator"), "headers[\"originator\"]")?;

    // body.userAgent === "antigravity" — body null throws here (after header reads)
    if matches!(body, Value::Null) {
        return Err("TypeError: Cannot read properties of null (reading 'userAgent')".to_string());
    }
    let body_ua = prop(&body, "userAgent");
    if body_ua.and_then(as_str).as_deref() == Some("antigravity") {
        return Ok(Value::String("antigravity".to_string()));
    }

    if ua.contains("githubcopilotchat")
        || openai_intent == "conversation-panel"
        || initiator == "user"
    {
        return Ok(Value::String("github-copilot".to_string()));
    }
    if ua.contains("claude-cli") || ua.contains("claude-code") || x_app == "cli" {
        return Ok(Value::String("claude".to_string()));
    }
    if ua.contains("gemini-cli") {
        return Ok(Value::String("gemini-cli".to_string()));
    }
    if ua.contains("codex-tui")
        || ua.contains("codex-cli")
        || ua.contains("codex_cli_rs")
        || ua.contains("codex desktop")
        || originator.starts_with("codex_")
    {
        return Ok(Value::String("codex".to_string()));
    }
    if ua.contains("deepseek-tui") {
        return Ok(Value::String("deepseek-tui".to_string()));
    }
    Ok(Value::Null)
}

/// Port of `isNativePassthrough` (`open-sse/utils/clientDetector.js:56`).
pub fn is_native_passthrough(client_tool: Value, provider: Value) -> Result<Value, String> {
    if !js_truthy(&client_tool) {
        return Ok(Value::Bool(false));
    }
    let key = to_key_string(&client_tool);
    // NATIVE_PAIRS lookup: own keys only for the four ids; proto members are
    // truthy non-arrays → `.includes` TypeError.
    let native: Option<&'static [&'static str]> = match key.as_str() {
        "claude" => Some(&["claude", "anthropic"]),
        "gemini-cli" => Some(&["gemini-cli"]),
        "antigravity" => Some(&["antigravity"]),
        "codex" => Some(&["codex"]),
        _ => None,
    };
    let Some(list) = native else {
        // proto-member hits: "__proto__", "constructor", Object.prototype fns
        const PROTO_HITS: &[&str] = &[
            "__proto__",
            "constructor",
            "hasOwnProperty",
            "isPrototypeOf",
            "propertyIsEnumerable",
            "toLocaleString",
            "toString",
            "valueOf",
            "__defineGetter__",
            "__defineSetter__",
            "__lookupGetter__",
            "__lookupSetter__",
        ];
        if PROTO_HITS.contains(&key.as_str()) {
            return Err("TypeError: nativeProviders.includes is not a function".to_string());
        }
        return Ok(Value::Bool(false));
    };
    // provider.startsWith("anthropic-compatible")
    let pstr = match &provider {
        Value::Null => {
            return Err(
                "TypeError: Cannot read properties of null (reading 'startsWith')".to_string(),
            );
        }
        v if is_undef(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'startsWith')".to_string(),
            );
        }
        v => match as_str(v) {
            Some(s) => s,
            None => return Err("TypeError: provider.startsWith is not a function".to_string()),
        },
    };
    let normalized = if pstr.starts_with("anthropic-compatible") {
        "anthropic".to_string()
    } else {
        pstr
    };
    Ok(Value::Bool(list.iter().any(|p| *p == normalized)))
}
