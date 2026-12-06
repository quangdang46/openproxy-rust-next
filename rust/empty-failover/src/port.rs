//! Port of `open-sse/services/emptyFailover.js` (sync exports).
//!
//! `peekStreamForContent` / `reconstructStream` stay JS-side (streams).
//! `scanSSEBuffer` mutates `state` → `scan_sse_buffer_edits` returns
//! `{edits, state}`; the adapter replays the edits.
//!
//! `parseSSELine` is inlined (non-ollama branch only — `inspectSSELine`
//! always calls it with the default `format`).

use serde_json::{Map, Value, json};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS truthiness for wire values (marker-aware).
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
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                return n != 0.0 && !n.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            true
        }
    }
}

const JS_WS: &[char] = &[
    ' ', '\t', '\n', '\r', '\u{0b}', '\u{0c}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}',
    '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}',
    '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c| JS_WS.contains(&c))
}

/// `String(v)` — enough fidelity for property keys / finish reasons.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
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
        Value::Object(_) => {
            if is_undef(v) {
                return "undefined".into();
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return String::from_utf16_lossy(&units);
            }
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_bridge::js::number_to_string(n);
            }
            if marker(v, "$date").is_some() {
                return "Invalid Date".into();
            }
            if marker(v, "$map").is_some() {
                return "[object Map]".into();
            }
            if marker(v, "$set").is_some() {
                return "[object Set]".into();
            }
            if marker(v, "$bigint").is_some() {
                return marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .unwrap_or_default()
                    .to_string();
            }
            "[object Object]".into()
        }
    }
}

/// A wire string value (plain or `$utf16`) → Rust String. Non-strings → None.
fn as_js_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
        _ => None,
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?.get(key)
}

fn type_error_reading(recv: &str, key: &str) -> String {
    format!("TypeError: Cannot read properties of {recv} (reading '{key}')")
}

fn type_error_not_fn(name: &str) -> String {
    format!("TypeError: {name} is not a function")
}

/// `typeof s === "string" && s.length > 0` (UTF-16 units).
fn non_empty_string(v: Option<&Value>) -> bool {
    match v {
        Some(x) => match js_bridge::js::string_units(x) {
            Some(u) => !u.is_empty(),
            None => false,
        },
        None => false,
    }
}

// ---- schema constants (open-sse/translator/schema/*) -------------------------

// CLAUDE_EVENT / CLAUDE_DELTA / CLAUDE_BLOCK (relevant subset)
const CLAUDE_EVENT_CONTENT_BLOCK_DELTA: &str = "content_block_delta";
const CLAUDE_EVENT_CONTENT_BLOCK_START: &str = "content_block_start";
const CLAUDE_EVENT_MESSAGE_DELTA: &str = "message_delta";
const CLAUDE_DELTA_TEXT: &str = "text_delta";
const CLAUDE_DELTA_INPUT_JSON: &str = "input_json_delta";
const CLAUDE_BLOCK_TEXT: &str = "text";
const CLAUDE_BLOCK_TOOL_USE: &str = "tool_use";

const RESPONSES_EVENT_PREFIX: &str = "response.";
const RESPONSES_OUTPUT_TEXT_DELTA: &str = "response.output_text.delta";
const RESPONSES_FUNCTION_CALL_ARGUMENTS_DELTA: &str = "response.function_call_arguments.delta";
const RESPONSES_CUSTOM_TOOL_CALL_INPUT_DELTA: &str = "response.custom_tool_call_input.delta";
const RESPONSES_OUTPUT_TEXT_DONE: &str = "response.output_text.done";
const RESPONSES_OUTPUT_ITEM_ADDED: &str = "response.output_item.added";
const RESPONSES_OUTPUT_ITEM_DONE: &str = "response.output_item.done";
const RESPONSES_COMPLETED: &str = "response.completed";
const RESPONSES_INCOMPLETE: &str = "response.incomplete";
const RESPONSES_FAILED: &str = "response.failed";

const RESPONSES_ITEM_FUNCTION_CALL: &str = "function_call";
const RESPONSES_ITEM_CUSTOM_TOOL_CALL: &str = "custom_tool_call";

const OPENAI_FINISH_STOP: &str = "stop";
const OPENAI_FINISH_LENGTH: &str = "length";
const OPENAI_FINISH_CONTENT_FILTER: &str = "content_filter";
const RESPONSES_STATUS_INCOMPLETE: &str = "incomplete";
const RESPONSES_STATUS_FAILED: &str = "failed";

/// `NO_RETRY_EMPTY_FINISH` = { "content_filter" }.
fn no_retry_empty_finish(finish_reason: &Value) -> bool {
    js_to_string(finish_reason).to_lowercase() == "content_filter"
}

// ---- toOpenAIFinish (claude branch only — the sole call site) -----------------

/// `toOpenAIFinish(reason, "claude")`.
fn to_openai_finish_claude(reason: &Value) -> Value {
    let out = match as_js_string(reason).as_deref() {
        Some("end_turn") | Some("stop_sequence") => "stop",
        Some("max_tokens") => "length",
        Some("tool_use") => "tool_calls",
        Some("refusal") => "content_filter",
        _ => "stop",
    };
    json!(out)
}

// ---- deltaHasClientContent ----------------------------------------------------

/// Port of `deltaHasClientContent` (`emptyFailover.js:36`).
pub fn delta_has_client_content(delta: Value) -> Result<Value, String> {
    // `!delta || typeof delta !== "object"` → false.
    if !js_truthy(&delta) || !matches!(delta, Value::Object(_) | Value::Array(_)) {
        return Ok(json!(false));
    }
    let c = prop(&delta, "content");
    if let Some(cv) = c
        && non_empty_string(Some(cv))
    {
        return Ok(json!(true));
    }
    if let Some(Value::Array(a)) = c
        && !a.is_empty()
    {
        return Ok(json!(true));
    }
    if let Some(Value::Array(a)) = prop(&delta, "tool_calls")
        && !a.is_empty()
    {
        return Ok(json!(true));
    }
    if non_empty_string(prop(&delta, "output_text")) {
        return Ok(json!(true));
    }
    Ok(json!(false))
}

// ---- inspectSSELine ------------------------------------------------------------

/// `line.trimStart()` — JS whitespace set on the START only.
fn js_trim_start(s: &str) -> &str {
    s.trim_start_matches(|c| JS_WS.contains(&c))
}

fn info(content: bool, finish_reason: Value) -> Value {
    json!({ "content": content, "finishReason": finish_reason })
}

/// Port of `inspectClaudeEvent` (`emptyFailover.js:56`).
fn inspect_claude_event(obj: &Value) -> Value {
    let mut content = false;
    let mut finish_reason = Value::Null;
    let t = prop(obj, "type").and_then(as_js_string);
    let empty = Value::Object(Map::new());
    match t.as_deref() {
        Some(CLAUDE_EVENT_CONTENT_BLOCK_DELTA) => {
            // `const d = obj.delta || {}`
            let d = match prop(obj, "delta") {
                Some(dv) if js_truthy(dv) => dv,
                _ => &empty,
            };
            let dt = prop(d, "type").and_then(as_js_string);
            match dt.as_deref() {
                Some(CLAUDE_DELTA_TEXT) => {
                    content = non_empty_string(prop(d, "text"));
                }
                Some(CLAUDE_DELTA_INPUT_JSON) => {
                    content = non_empty_string(prop(d, "partial_json"));
                }
                _ => {}
            }
        }
        Some(CLAUDE_EVENT_CONTENT_BLOCK_START) => {
            let b = match prop(obj, "content_block") {
                Some(bv) if js_truthy(bv) => bv,
                _ => &empty,
            };
            let bt = prop(b, "type").and_then(as_js_string);
            match bt.as_deref() {
                Some(CLAUDE_BLOCK_TOOL_USE) => content = true,
                Some(CLAUDE_BLOCK_TEXT) => content = non_empty_string(prop(b, "text")),
                _ => {}
            }
        }
        Some(CLAUDE_EVENT_MESSAGE_DELTA) => {
            // `obj.delta?.stop_reason` — optional chain on the RAW delta.
            let stop = prop(obj, "delta")
                .filter(|d| !d.is_null() && !is_undef(d))
                .and_then(|d| prop(d, "stop_reason"));
            if let Some(sr) = stop
                && js_truthy(sr)
            {
                finish_reason = to_openai_finish_claude(sr);
            }
        }
        _ => {}
    }
    info(content, finish_reason)
}

/// Port of `inspectResponsesEvent` (`emptyFailover.js:81`).
fn inspect_responses_event(obj: &Value) -> Value {
    let mut content = false;
    let mut finish_reason = Value::Null;
    let t = prop(obj, "type").and_then(as_js_string);
    match t.as_deref() {
        Some(RESPONSES_OUTPUT_TEXT_DELTA)
        | Some(RESPONSES_FUNCTION_CALL_ARGUMENTS_DELTA)
        | Some(RESPONSES_CUSTOM_TOOL_CALL_INPUT_DELTA) => {
            content = non_empty_string(prop(obj, "delta"));
        }
        Some(RESPONSES_OUTPUT_TEXT_DONE) => {
            content = non_empty_string(prop(obj, "text"));
        }
        Some(RESPONSES_OUTPUT_ITEM_ADDED) | Some(RESPONSES_OUTPUT_ITEM_DONE) => {
            // `RESPONSES_TOOL_ITEMS.has(obj.item?.type)` — SameValueZero on the
            // raw type; only exact strings match.
            let it = prop(obj, "item")
                .filter(|i| !i.is_null() && !is_undef(i))
                .and_then(|i| prop(i, "type"));
            content = it.and_then(as_js_string).is_some_and(|s| {
                s == RESPONSES_ITEM_FUNCTION_CALL || s == RESPONSES_ITEM_CUSTOM_TOOL_CALL
            });
        }
        Some(RESPONSES_COMPLETED) => {
            finish_reason = json!(OPENAI_FINISH_STOP);
        }
        Some(RESPONSES_INCOMPLETE) => {
            let reason = prop(obj, "response")
                .filter(|r| !r.is_null() && !is_undef(r))
                .and_then(|r| prop(r, "incomplete_details"))
                .filter(|d| !d.is_null() && !is_undef(d))
                .and_then(|d| prop(d, "reason"));
            finish_reason = match reason.and_then(as_js_string).as_deref() {
                Some("max_output_tokens") => json!(OPENAI_FINISH_LENGTH),
                Some("content_filter") => json!(OPENAI_FINISH_CONTENT_FILTER),
                _ => json!(RESPONSES_STATUS_INCOMPLETE),
            };
        }
        Some(RESPONSES_FAILED) => {
            finish_reason = json!(RESPONSES_STATUS_FAILED);
        }
        _ => {}
    }
    info(content, finish_reason)
}

/// Non-ollama `parseSSELine` (the only branch `inspectSSELine` can reach).
fn parse_sse_line_peek(line: &str) -> Option<Value> {
    if line.is_empty() {
        return None; // `!line` → null
    }
    let first = line.encode_utf16().next().unwrap_or(0);
    if first != 100 {
        return None; // charCodeAt(0) !== 'd'
    }
    let units: Vec<u16> = line.encode_utf16().collect();
    let data = if units.len() > 5 {
        String::from_utf16_lossy(&units[5..])
    } else {
        String::new()
    };
    let data = js_trim(&data);
    if data == "[DONE]" {
        return Some(json!({ "done": true }));
    }
    serde_json::from_str::<Value>(data).ok()
}

/// Port of `inspectSSELine` (`emptyFailover.js:111`).
pub fn inspect_sse_line(line: Value) -> Result<Value, String> {
    // `line.trimStart()` — throws on null/undefined/non-string.
    if line.is_null() {
        return Err(type_error_reading("null", "trimStart"));
    }
    if is_undef(&line) {
        return Err(type_error_reading("undefined", "trimStart"));
    }
    let Some(ls) = as_js_string(&line) else {
        return Err(type_error_not_fn("line.trimStart"));
    };
    let trimmed = js_trim_start(&ls).to_string();
    let Some(parsed) = parse_sse_line_peek(&trimmed) else {
        return Ok(info(false, Value::Null));
    };
    // `!parsed || parsed.done` — parsed could be any JSON value.
    if !js_truthy(&parsed) {
        return Ok(info(false, Value::Null));
    }
    if prop(&parsed, "done").is_some_and(js_truthy) {
        return Ok(info(false, Value::Null));
    }
    // `typeof parsed.type === "string" && !Array.isArray(parsed.choices)`
    let is_string_type = prop(&parsed, "type").is_some_and(|t| as_js_string(t).is_some());
    let choices_is_array = matches!(prop(&parsed, "choices"), Some(Value::Array(_)));
    if is_string_type && !choices_is_array {
        let t = prop(&parsed, "type")
            .and_then(as_js_string)
            .unwrap_or_default();
        return Ok(if t.starts_with(RESPONSES_EVENT_PREFIX) {
            inspect_responses_event(&parsed)
        } else {
            inspect_claude_event(&parsed)
        });
    }
    // `for (const choice of parsed.choices || [])` — JS iterates: strings →
    // UTF-16 units, arrays → elements, Map → [k,v] pairs, Set → values,
    // Uint8Array → numbers. Other truthy values throw.
    let choices = prop(&parsed, "choices");
    let iter: Vec<Value> = match choices {
        Some(v) if js_truthy(v) => {
            if let Some(u) = js_bridge::js::string_units(v) {
                u.iter().map(|c| js_bridge::js::utf16_string(&[*c])).collect()
            } else if let Value::Array(a) = v {
                a.clone()
            } else if let Some(m) = marker(v, "$map") {
                // Map iterator yields [key, value] entry arrays.
                m.as_array()
                    .map(|entries| {
                        entries
                            .iter()
                            .filter_map(|e| e.as_array())
                            .map(|pair| Value::Array(pair.clone()))
                            .collect()
                    })
                    .unwrap_or_default()
            } else if let Some(s) = marker(v, "$set") {
                s.as_array().cloned().unwrap_or_default()
            } else if let Some(b) = marker(v, "$bytes") {
                b.as_array().cloned().unwrap_or_default()
            } else {
                // V8 fallback description for a member-expression receiver:
                // "<desc> is not iterable (cannot read property
                // Symbol(Symbol.iterator))".
                let desc = if let Some(n) = js_bridge::js::as_number(v) {
                    format!("number {}", js_bridge::js::number_to_string(n))
                } else if let Some(b) = marker(v, "$bigint") {
                    format!("bigint {}", b.as_str().unwrap_or_default())
                } else {
                    match v {
                        Value::Bool(b) => format!("boolean {b}"),
                        Value::Object(_) => "object".to_string(),
                        _ => js_to_string(v),
                    }
                };
                return Err(format!(
                    "TypeError: {desc} is not iterable (cannot read property Symbol(Symbol.iterator))"
                ));
            }
        }
        _ => Vec::new(),
    };
    let mut content = false;
    let mut finish_reason = Value::Null;
    for choice in &iter {
        // `choice.delta || choice.message || {}` — null/undefined choice throws.
        if choice.is_null() {
            return Err(type_error_reading("null", "delta"));
        }
        if is_undef(choice) {
            return Err(type_error_reading("undefined", "delta"));
        }
        let d = prop(choice, "delta");
        let m = prop(choice, "message");
        let picked = match (d, m) {
            (Some(x), _) if js_truthy(x) => x,
            (_, Some(x)) if js_truthy(x) => x,
            _ => &Value::Object(Map::new()),
        };
        if delta_has_client_content(picked.clone())? == json!(true) {
            content = true;
        }
        if let Some(fr) = prop(choice, "finish_reason")
            && js_truthy(fr)
        {
            finish_reason = fr.clone();
        }
    }
    Ok(info(content, finish_reason))
}

// ---- scanSSEBuffer ---------------------------------------------------------------

/// Port of `scanSSEBuffer` (`emptyFailover.js:128`) → `{edits, state}`.
/// `state` defaults to `{sawContent:false, finishReason:null}` when omitted
/// or `undefined`; `null`/primitives throw the strict-mode assignment error.
pub fn scan_sse_buffer_edits(text: Value, state: Value) -> Result<Value, String> {
    // `text.split("\n")` — throws on null/undefined/non-string.
    if text.is_null() {
        return Err(type_error_reading("null", "split"));
    }
    if is_undef(&text) {
        return Err(type_error_reading("undefined", "split"));
    }
    let Some(ts) = as_js_string(&text) else {
        return Err(type_error_not_fn("text.split"));
    };
    let mut st = if is_undef(&state) {
        json!({ "sawContent": false, "finishReason": null })
    } else {
        state.clone()
    };
    // `state.pending = …` — strict-mode assignment throws on primitives with
    // "Cannot create property 'pending' on <type> '<value>'" (null/undefined
    // use the "Cannot set properties of" form; undefined never reaches here —
    // the default parameter covers it).
    if !matches!(st, Value::Object(_) | Value::Array(_)) {
        let msg = match &st {
            Value::Null => "Cannot set properties of null (setting 'pending')".to_string(),
            Value::Bool(b) => format!("Cannot create property 'pending' on boolean '{b}'"),
            Value::Number(n) => format!(
                "Cannot create property 'pending' on number '{}'",
                js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            ),
            _ => {
                let s = js_to_string(&st);
                format!("Cannot create property 'pending' on string '{s}'")
            }
        };
        return Err(format!("TypeError: {msg}"));
    }
    // `text.split("\n")` keeps '\r'; last element is the pending fragment.
    let mut parts: Vec<&str> = ts.split('\n').collect();
    let pending = parts.pop().unwrap_or("").to_string();

    // JS assignment order: `pending` first, then sawContent / finishReason in
    // first-assignment order while scanning lines.
    let mut order: Vec<&'static str> = vec!["pending"];
    let mut saw_content_set = false;
    let mut finish_reason: Option<Value> = None;
    for line in &parts {
        let r = inspect_sse_line(json!(line))?;
        if prop(&r, "content").is_some_and(js_truthy) && !saw_content_set {
            // `state.sawContent = true` fires on EVERY content line, but the
            // key is only inserted on the first.
            if prop(&st, "sawContent") != Some(&json!(true)) {
                order.push("sawContent");
            }
            saw_content_set = true;
        }
        if let Some(fr) = prop(&r, "finishReason")
            && js_truthy(fr)
        {
            if finish_reason.is_none() {
                order.push("finishReason");
            }
            finish_reason = Some(fr.clone());
        }
    }
    // Build edits + mutated state clone in JS insertion order.
    let mut edits = Vec::new();
    for key in &order {
        let (op_key, value) = match *key {
            "pending" => ("pending", json!(pending)),
            "sawContent" => ("sawContent", json!(true)),
            _ => ("finishReason", finish_reason.clone().unwrap_or(Value::Null)),
        };
        edits.push(json!({ "op": "set", "path": [op_key], "value": value }));
    }
    // `state` may be an Array — JS named-prop assignment works there too, but
    // serde can't hold named props on arrays; edits still replay correctly.
    if let Value::Object(m) = &mut st {
        for key in &order {
            let value = match *key {
                "pending" => json!(pending),
                "sawContent" => json!(true),
                _ => finish_reason.clone().unwrap_or(Value::Null),
            };
            m.insert((*key).to_string(), value);
        }
    }
    Ok(json!({ "edits": edits, "state": st }))
}

// ---- isNoRetryFinish -------------------------------------------------------------

/// Port of `isNoRetryFinish` (`emptyFailover.js:142`).
pub fn is_no_retry_finish(finish_reason: Value) -> Result<Value, String> {
    if !js_truthy(&finish_reason) {
        return Ok(json!(false));
    }
    Ok(json!(no_retry_empty_finish(&finish_reason)))
}
