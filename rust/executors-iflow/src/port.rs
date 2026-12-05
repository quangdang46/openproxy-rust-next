//! The Rust port of `rust/executors-iflow/oracle.mjs`.
//!
//! Ported: `createIFlowSignature` (HMAC-SHA256 over
//! `${userAgent}:${sessionID}:${timestamp}`, empty apiKey → `""`),
//! `transformRequest` (clone + conditional `stream_options` injection).
//! js_only: `generateUUID` (randomUUID), `buildHeaders` (randomUUID +
//! Date.now), `buildUrl`, the `IFlowExecutor` class.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::js;

/// JS truthiness of a JSON value (undefined marker counts as falsy).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        // Arrays and objects are always truthy in JS, even when empty.
        Value::Array(_) => true,
        Value::Object(o) => {
            if o.len() == 1 {
                if o.contains_key("$undefined") {
                    return false;
                }
            }
            true
        }
    }
}

/// JS `ToString` for template-literal interpolation.
fn to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|item| {
                // Array#join renders null/undefined as "" and recurses.
                if item.is_null() || js::is_undefined(item) {
                    String::new()
                } else {
                    to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 && o.contains_key("$undefined") {
                "undefined".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// Node ERR_INVALID_ARG_TYPE "Received …" clause for the observed types.
fn received_desc(v: &Value) -> String {
    match v {
        Value::Array(_) => "Received an instance of Array".to_string(),
        Value::Object(o) => {
            if o.len() == 1 && o.contains_key("$undefined") {
                "Received type undefined (undefined)".to_string()
            } else {
                "Received an instance of Object".to_string()
            }
        }
        Value::Bool(b) => format!("Received type boolean ({b})"),
        Value::Number(n) => format!(
            "Received type number ({})",
            js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
        ),
        // Unreachable: strings returned earlier, null/undefined are falsy.
        Value::String(_) | Value::Null => "Received an instance of Object".to_string(),
    }
}

/// HMAC-SHA256 (RFC 2104) keyed by `key`, message `msg`, lowercase hex.
fn hmac_sha256_hex(key: &[u8], msg: &[u8]) -> String {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        let d = Sha256::digest(key);
        k[..32].copy_from_slice(&d);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(msg);
    let inner_digest = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    outer
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Port of `createIFlowSignature` (`oracle.mjs`): `!apiKey` → `""`;
/// payload is the template literal `${userAgent}:${sessionID}:${timestamp}`;
/// HMAC key/message are the JS string forms (UTF-8).
pub fn create_i_flow_signature(
    user_agent: Value,
    session_id: Value,
    timestamp: Value,
    api_key: Value,
) -> Result<Value, String> {
    if !truthy(&api_key) {
        return Ok(json!(""));
    }
    // `crypto.createHmac("sha256", apiKey)` throws ERR_INVALID_ARG_TYPE for a
    // truthy non-string key before any hashing happens.
    if !matches!(api_key, Value::String(_)) {
        return Err(format!(
            "The \"key\" argument must be of type string or an instance of ArrayBuffer, Buffer, TypedArray, DataView, KeyObject, or CryptoKey. {}",
            received_desc(&api_key)
        ));
    }
    let payload = format!(
        "{}:{}:{}",
        to_string(&user_agent),
        to_string(&session_id),
        to_string(&timestamp)
    );
    Ok(json!(hmac_sha256_hex(
        to_string(&api_key).as_bytes(),
        payload.as_bytes()
    )))
}

/// Port of `transformRequest` (`oracle.mjs`): clone, then
/// `if (stream && body.messages && !body.stream_options)
///    body.stream_options = { include_usage: true }`.
pub fn transform_request(
    model: Value,
    body: Value,
    stream: Value,
    credentials: Value,
) -> Result<Value, String> {
    let _ = (&model, &credentials);
    // JSON.parse(JSON.stringify(body)) — the wire value is already JSON, so a
    // deep clone is the observable equivalent.
    let mut clone = body.clone();
    if truthy(&stream) {
        // `body.messages` — null/undefined throw the V8 TypeError; other
        // primitives box and yield undefined (falsy).
        let messages = match &clone {
            Value::Null => {
                return Err(
                    "Cannot read properties of null (reading 'messages')".into()
                )
            }
            Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => {
                return Err(
                    "Cannot read properties of undefined (reading 'messages')"
                        .into(),
                )
            }
            Value::Object(o) => o.get("messages").cloned(),
            _ => None,
        };
        if messages.as_ref().map(truthy).unwrap_or(false) {
            if let Value::Object(o) = &mut clone {
                let has_stream_options = o
                    .get("stream_options")
                    .map(|v| !truthy(v))
                    .unwrap_or(true);
                if has_stream_options {
                    let mut so = Map::new();
                    so.insert("include_usage".to_string(), json!(true));
                    o.insert("stream_options".to_string(), Value::Object(so));
                }
            }
        }
    }
    Ok(clone)
}
