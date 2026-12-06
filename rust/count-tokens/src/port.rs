//! The Rust port of `src/app/api/v1/messages/count_tokens/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.
//!
//! `OPTIONS` and `POST` stay in JS (HTTP Response boundary — see rust-anything.json
//! `js_only`); `POST` delegates counting to `estimateAnthropicInputTokens` below.

#![forbid(unsafe_code)]

use serde_json::Value;

/// JS `String.prototype.length` counts UTF-16 code units, not bytes or chars.
fn utf16_len(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

/// Port of `countValueChars` (`route.js:15`): sum of UTF-16 lengths over a JSON
/// value. `null`/`undefined` -> 0; numbers/booleans contribute `String(v).length`;
/// arrays sum items; objects sum `key.length + countValueChars(value)`.
/// Other JS types (function/symbol/bigint) cannot arrive over JSON and count 0.
fn count_value_chars(value: Option<&Value>) -> f64 {
    let Some(value) = value else { return 0.0 };
    match value {
        Value::Null => 0.0,
        Value::String(s) => utf16_len(s),
        Value::Number(n) => {
            // String(number): JS prints the f64 shortest round-trip form.
            utf16_len(&js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)))
        }
        Value::Bool(b) => utf16_len(if *b { "true" } else { "false" }),
        Value::Array(items) => items.iter().map(|item| count_value_chars(Some(item))).sum(),
        Value::Object(map) => map
            .iter()
            .map(|(key, item)| utf16_len(key) + count_value_chars(Some(item)))
            .sum(),
    }
}

/// Port of `countContentBlockChars` (`route.js:34`).
fn count_content_block_chars(block: Option<&Value>) -> f64 {
    let Some(block) = block else { return 0.0 };
    if block.is_null() {
        return 0.0;
    }
    if let Value::String(s) = block {
        return utf16_len(s);
    }
    // JS `typeof block !== "object"` -> numbers/booleans go through countValueChars.
    // Arrays are `typeof "object"` in JS: they have no `.type`, so they land in the
    // `default` branch and countValueChars sums them — same result either way.
    if !block.is_object() {
        return count_value_chars(Some(block));
    }
    let block_type = block.get("type").and_then(Value::as_str);
    match block_type {
        Some("text") => count_value_chars(block.get("text")),
        Some("tool_use") => {
            count_value_chars(block.get("name")) + count_value_chars(block.get("input"))
        }
        Some("tool_result") => count_value_chars(block.get("content")),
        Some("thinking") => count_value_chars(block.get("thinking")),
        _ => count_value_chars(Some(block)),
    }
}

/// Port of `countMessageChars` (`route.js:52`).
fn count_message_chars(message: Option<&Value>) -> f64 {
    // `!message || typeof message !== "object"` -> 0. `null` is falsy; arrays are
    // objects but have no `.content` key, so they contribute 0 via countValueChars.
    let Some(message) = message else { return 0.0 };
    if !message.is_object() || message.is_null() {
        return 0.0;
    }
    let content = message.get("content");
    match content {
        Some(Value::String(s)) => utf16_len(s),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|block| count_content_block_chars(Some(block)))
            .sum(),
        other => count_value_chars(other),
    }
}

/// Port of `estimateAnthropicInputTokens` (`route.js:61`).
///
/// JS signature is `estimateAnthropicInputTokens(body = {})`: `undefined`/missing
/// uses `{}`, but an explicit `null` throws `TypeError: Cannot read properties of
/// null (reading 'messages')` — reproduced here. Non-object primitives box and
/// read as `undefined` properties, contributing 0. The wire encodes `undefined`
/// as the `$undefined` marker, distinct from `null`.
pub fn estimate_anthropic_input_tokens(body: Value) -> Result<Value, String> {
    let body = if js_bridge::js::is_undefined(&body) {
        Value::Object(serde_json::Map::new())
    } else {
        body
    };
    if body.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'messages')".to_string());
    }
    let messages = body.get("messages").and_then(Value::as_array);
    let mut total_chars =
        count_value_chars(body.get("system")) + count_value_chars(body.get("tools"));
    if let Some(messages) = messages {
        for msg in messages {
            total_chars += count_message_chars(Some(msg));
        }
    }
    // Math.ceil(totalChars / 4): totalChars is a non-negative integer.
    Ok(serde_json::json!(((total_chars / 4.0).ceil()) as u64))
}
