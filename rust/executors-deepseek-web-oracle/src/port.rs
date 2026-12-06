//! The Rust port of `rust/executors-deepseek-web-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

use js_bridge::js;
/// `obj[key]` — `null`/`undefined` yield `None` (optional chaining),
/// primitives box to `undefined`.
fn opt_prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(o) if !js::is_undef(obj) => o.get(key),
        Value::Array(_) => None,
        _ => None,
    }
}

/// `typeof v === "number"` incl. `$num` transport markers.
fn is_js_number(v: &Value) -> bool {
    match v {
        Value::Number(_) => true,
        Value::Object(o) if o.len() == 1 => o.contains_key("$num"),
        _ => false,
    }
}

/// JS `ToNumber`→string for the `${code}` template of a numeric value.
fn num_to_string(v: &Value) -> String {
    match v {
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Object(o) if o.len() == 1 => {
            if let Some(s) = o.get("$num").and_then(|x| x.as_str()) {
                match s {
                    "NaN" => "NaN".to_string(),
                    "Infinity" => "Infinity".to_string(),
                    "-Infinity" => "-Infinity".to_string(),
                    "-0" => "0".to_string(),
                    _ => s
                        .parse::<f64>()
                        .map(js::number_to_string)
                        .unwrap_or_else(|_| "NaN".to_string()),
                }
            } else {
                "NaN".to_string()
            }
        }
        _ => js::js_to_string(v),
    }
}

// ─── resolveModelOptions ─────────────────────────────────────────────────────

/// Port of `resolveModelOptions` (`oracle.mjs`).
pub fn resolve_model_options(model: Value, body_obj: Value) -> Result<Value, String> {
    // `(model || "").toLowerCase()` — falsy → ""; truthy non-strings throw.
    let m_val = if js::js_truthy(&model) {
        model
    } else {
        Value::String(String::new())
    };
    if !js::js_is_string(&m_val) {
        return Err("(model || \"\").toLowerCase is not a function".into());
    }
    let m = js::string_text(&m_val).unwrap_or_default().to_lowercase();

    let model_type = if m.contains("pro") || m.contains("expert") {
        "expert"
    } else {
        "default"
    };

    let body_bool = |key: &str| -> bool { opt_prop(&body_obj, key) == Some(&Value::Bool(true)) };
    // `bodyObj?.x === true` — strict equality with `true`.
    let thinking_enabled = m.contains("r1")
        || m.contains("think")
        || m.contains("reason")
        || body_bool("thinking_enabled")
        || body_bool("thinking")
        || opt_prop(&body_obj, "reasoning_effort").is_some_and(js::js_truthy);

    let search_enabled = m.contains("search")
        || body_bool("search_enabled")
        || body_bool("search")
        || body_bool("web_search");

    let mut out = Map::new();
    out.insert("modelType".to_string(), json!(model_type));
    out.insert("thinkingEnabled".to_string(), json!(thinking_enabled));
    out.insert("searchEnabled".to_string(), json!(search_enabled));
    Ok(Value::Object(out))
}

// ─── parseDeepSeekErrorPayload ───────────────────────────────────────────────

/// Port of `parseDeepSeekErrorPayload` (`oracle.mjs`).
pub fn parse_deep_seek_error_payload(payload: Value) -> Result<Value, String> {
    // `!payload || typeof payload !== "object"` → null. Arrays count as objects.
    if !js::js_truthy(&payload) || !matches!(payload, Value::Object(_) | Value::Array(_)) {
        return Ok(Value::Null);
    }
    let code = opt_prop(&payload, "code").filter(|c| is_js_number(c));
    let msg = opt_prop(&payload, "msg");
    let biz_msg = opt_prop(&payload, "data").and_then(|d| opt_prop(d, "biz_msg"));
    let message_raw = if msg.is_some_and(js::js_is_string) {
        js::string_text(msg.unwrap()).unwrap_or_default()
    } else if biz_msg.is_some_and(js::js_is_string) {
        js::string_text(biz_msg.unwrap()).unwrap_or_default()
    } else {
        String::new()
    };

    if let Some(code_v) = code {
        // `code !== undefined && code !== 0` — -0 === 0 in JS.
        let is_zero = match code_v {
            Value::Number(n) => n.as_f64() == Some(0.0),
            _ => false, // $num "-0" handled below
        } || matches!(code_v, Value::Object(o) if o.len() == 1
            && o.get("$num").and_then(|x| x.as_str()) == Some("-0"));
        if !is_zero {
            let message = if message_raw.is_empty() {
                format!("DeepSeek error {}", num_to_string(code_v))
            } else {
                message_raw
            };
            let mut out = Map::new();
            out.insert("code".to_string(), code_v.clone());
            out.insert("message".to_string(), json!(message));
            return Ok(Value::Object(out));
        }
    }
    Ok(Value::Null)
}
