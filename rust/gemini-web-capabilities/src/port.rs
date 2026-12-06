//! Port of `open-sse/executors/gemini-web/capabilities.js` — request-contract
//! guards for the gemini-web executor (no thinking-budget or forced
//! tool_choice on the wire). `GEMINI_WEB_UNSUPPORTED_CONTROL_CODE` stays a
//! JS literal.

use serde_json::{Map, Value};

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$undefined").is_some() {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

fn member_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(entries) = marker(v, "$utf16obj").and_then(|e| e.as_array()) {
        let ku: Vec<u16> = key.encode_utf16().collect();
        for pair in entries {
            if let Some(arr) = pair.as_array()
                && arr.len() == 2
                && let Some(u) = js_bridge::js::string_units(&arr[0])
                && u == ku
            {
                return Some(&arr[1]);
            }
        }
        return None;
    }
    v.as_object()?.get(key)
}

/// JS `String.prototype.trim` whitespace set (WhiteSpace + LineTerminator,
/// all BMP so u16 comparison is exact).
fn is_js_ws(u: u16) -> bool {
    matches!(u,
        0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A
        | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

/// `normalizeString(value)`: string → trim().toLowerCase() or null.
fn normalize_string(v: &Value) -> Option<String> {
    if js_typeof(v) != "string" {
        return None;
    }
    let units = js_bridge::js::string_units(v).unwrap_or_default();
    let mut a = 0usize;
    let mut b = units.len();
    while a < b && is_js_ws(units[a]) {
        a += 1;
    }
    while b > a && is_js_ws(units[b - 1]) {
        b -= 1;
    }
    if a >= b {
        return None;
    }
    Some(String::from_utf16_lossy(&units[a..b]).to_lowercase())
}

/// `isForcingToolChoice(toolChoice)`.
pub fn is_forcing_tool_choice(tool_choice: &Value) -> Value {
    if let Some(s) = normalize_string(tool_choice) {
        return Value::Bool(matches!(s.as_str(), "required" | "any"));
    }
    // `toolChoice && typeof toolChoice === "object" && !Array.isArray(toolChoice)`
    let is_obj = js_typeof(tool_choice) == "object"
        && !tool_choice.is_null()
        && !matches!(tool_choice, Value::Array(_));
    if is_obj
        && let Some(t) = member_get(tool_choice, "type")
            && let Some(s) = normalize_string(t)
        {
            return Value::Bool(matches!(s.as_str(), "function" | "tool" | "any"));
        }
    Value::Bool(false)
}

/// `requestsThinkingBudget(reasoningEffort)`.
pub fn requests_thinking_budget(reasoning_effort: &Value) -> Value {
    match normalize_string(reasoning_effort) {
        None => Value::Bool(false),
        Some(s) => Value::Bool(!matches!(s.as_str(), "none" | "minimal")),
    }
}

fn violation(param: &str, message: &str) -> Value {
    let mut o = Map::new();
    o.insert("param".into(), Value::String(param.into()));
    o.insert("message".into(), Value::String(message.into()));
    Value::Object(o)
}

/// `checkGeminiWebUnsupportedControls(body)` → {param,message}|null.
pub fn check_gemini_web_unsupported_controls(body: &Value) -> Value {
    // `if (!body || typeof body !== "object") return null`
    let is_obj = js_typeof(body) == "object" && !body.is_null();
    if !is_obj {
        return Value::Null;
    }
    // Member access on primitives would still work via boxing, but the
    // typeof guard already excluded them; arrays ARE objects here.
    let effort = member_get(body, "reasoning_effort").unwrap_or(&Value::Null);
    if matches!(requests_thinking_budget(effort), Value::Bool(true)) {
        return violation(
            "reasoning_effort",
            "Model provider \"gemini-web\" does not support \"reasoning_effort\". It drives the \
             gemini.google.com web UI through a typed prompt and has no thinking-budget control \
             to set, so any effort above \"minimal\" would be silently ignored. Remove \
             \"reasoning_effort\" (or send \"none\"/\"minimal\") or route to a reasoning-capable \
             model.",
        );
    }
    let tc = member_get(body, "tool_choice").unwrap_or(&Value::Null);
    if matches!(is_forcing_tool_choice(tc), Value::Bool(true)) {
        return violation(
            "tool_choice",
            "Model provider \"gemini-web\" cannot guarantee a forced tool call. Its tool support \
             is prompt-emulated — the model is asked to emit a tool block and may answer with \
             prose instead — so \"tool_choice\" values that require one (\"required\", \"any\", \
             or a named function) cannot be honored. Use \"auto\" to keep best-effort tool \
             calling, or route to a model with native function calling.",
        );
    }
    Value::Null
}
