//! The Rust port of `open-sse/utils/responsesStreamHelpers.js` (pure half).
//!
//! `getOpenAIResponsesEventName` / `isOpenAIResponsesTerminalEvent`.
//! `buildAbortedResponsesTerminalBytes` and
//! `formatIncompleteOpenAIResponsesStreamFailure` stay JS (`js_only`:
//! TextEncoder/Date.now/formatSSE dependencies).

#![forbid(unsafe_code)]

use serde_json::Value;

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
            // $num markers revive to numbers before truthiness is evaluated.
            if o.contains_key("$num")
                && let Some(n) = js_bridge::js::as_number(v)
            {
                return n != 0.0 && !n.is_nan();
            }
            true
        }
    }
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) => {
            js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u).to_string())
        }
        _ => None,
    }
}

/// `obj[key]` on a plain JSON object; undefined for non-objects/missing and
/// for wire string markers (JS primitives have no own properties here).
fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(o) if !is_undef(obj) => {
            if js_bridge::js::string_units(obj).is_some() {
                return None;
            }
            o.get(key)
        }
        _ => None,
    }
}

/// Port of `getOpenAIResponsesEventName` (`open-sse/utils/responsesStreamHelpers.js:13`).
pub fn get_open_ai_responses_event_name(event_name: Value, chunk: Value) -> Result<Value, String> {
    if js_truthy(&event_name) {
        return Ok(event_name);
    }
    // `chunk && typeof chunk.type === "string"` — falsy chunk short-circuits;
    // primitive chunks box to undefined `.type`.
    if js_truthy(&chunk)
        && let Some(t) = prop(&chunk, "type")
        && let Some(s) = as_str(t)
    {
        return Ok(Value::String(s));
    }
    Ok(Value::Null)
}

/// Port of `isOpenAIResponsesTerminalEvent` (`open-sse/utils/responsesStreamHelpers.js:19`).
pub fn is_open_ai_responses_terminal_event(
    event_name: Value,
    chunk: Value,
) -> Result<Value, String> {
    let type_v = get_open_ai_responses_event_name(event_name, chunk.clone())?;
    if let Some(s) = as_str(&type_v)
        && matches!(
            s.as_str(),
            "response.completed" | "response.done" | "response.failed" | "error"
        )
    {
        return Ok(Value::Bool(true));
    }
    // `chunk?.response?.status` — optional chaining; primitives yield undefined.
    let status = prop(&chunk, "response").and_then(|r| prop(r, "status"));
    let status_s = status.and_then(as_str);
    Ok(Value::Bool(
        status_s.as_deref() == Some("completed") || status_s.as_deref() == Some("failed"),
    ))
}
