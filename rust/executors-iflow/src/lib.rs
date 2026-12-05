//! iFlow executor helpers — real Rust port of the two deterministic
//! exports of 9router `open-sse/executors/iflow.js`
//! (`createIFlowSignature` at lines 29–35, `transformRequest` at 99–105).
//!
//! Real API:
//! - [`create_iflow_signature`] — HMAC-SHA256 over
//!   `"<user_agent>:<session_id>:<timestamp>"`, keyed by `api_key`;
//!   an empty key yields `""`.
//! - [`signature_from_json`] — replay helper applying the original's
//!   falsy-key short-circuit and Node's `ERR_INVALID_ARG_TYPE` for a
//!   truthy non-string key.
//! - [`transform_request`] — clones the request body and injects
//!   `stream_options = { include_usage: true }` for truthy `stream`
//!   when the body has truthy `messages` and no truthy `stream_options`.
//!
//! The payload components are plain strings in real use (the JS original
//! interpolates them into a template literal). [`SignatureInput::from_json`]
//! decodes the recorded corpus's wire markers so the replay harness can
//! exercise JS coercion edge cases; the typed API itself is string-only.
//! Request bodies are arbitrary provider JSON, so `transform_request`
//! takes and returns `serde_json::Value` (plan §2.2 arbitrary-JSON
//! boundary).
//!
//! `generateUUID` (crypto.randomUUID), `buildHeaders` (randomUUID +
//! Date.now), `buildUrl`, and the `IFlowExecutor` class stay JS-only —
//! they are nondeterministic or bound to the executor/config state and
//! are not among the ported exports (`rust-anything.json`).
//!
//! Recorded-case verification: `tests/recorded.rs` replays all 431
//! rust-anything cases through this API; `tests/unit.rs` covers the
//! domain semantics the corpus under-covers.
//!
//! Divergences (documented as `INTENTIONAL_CHANGE` candidates):
//! - JS `ToString` coercions of non-string payload components are
//!   available through `SignatureInput::from_json` but not through the
//!   typed `&str` constructor; unrepresentable JS values (`$bigint`,
//!   `$date`, `$map`, `$set`, `$buffer`, …) are skipped by replay.
//! - `body === undefined` in the oracle returns `undefined`; the JSON
//!   API uses `null` for absent/undefined bodies.
//! - The compat scaffold's `TypeError:` prefix on bridge decode
//!   failures is not part of the typed error contract.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` / the JS wrapper keep working
//! during the JS→Rust transition. Scheduled for deletion — see the
//! feature comment in `Cargo.toml`. The real API is `unsafe`-free;
//! the scaffold's `unsafe` buffer access prevents a crate-level
//! `#![forbid(unsafe_code)]` until the feature is removed.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

/// JS `ERR_INVALID_ARG_TYPE` message for a truthy non-string HMAC key.
pub const HMAC_KEY_TYPE_ERROR: &str = "The \"key\" argument must be of type string or an instance of ArrayBuffer, Buffer, TypedArray, DataView, KeyObject, or CryptoKey.";

/// V8 error for property access on `null`/`undefined` bodies.
pub const MESSAGES_TYPE_ERROR: &str = "Cannot read properties of null (reading 'messages')";

/// Parameters of `createIFlowSignature` (`iflow.js:29–35`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureInput {
    pub user_agent: String,
    pub session_id: String,
    pub timestamp: String,
    pub api_key: String,
}

impl SignatureInput {
    /// Typed constructor: the payload components are strings in real use.
    pub fn new(
        user_agent: impl Into<String>,
        session_id: impl Into<String>,
        timestamp: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self {
            user_agent: user_agent.into(),
            session_id: session_id.into(),
            timestamp: timestamp.into(),
            api_key: api_key.into(),
        }
    }

    /// Decode a recorded call, preserving the JS `ToString` coercions of
    /// the original template literal. `None` means a wire marker whose
    /// JS value is not representable as plain JSON (skip in replay).
    /// `$undefined` is honored as a falsy value.
    pub fn from_json(args: &[Value]) -> Option<Self> {
        let [user_agent, session_id, timestamp, api_key] = args else {
            return None;
        };
        fn js_string(v: &Value) -> Option<String> {
            match v {
                Value::Null => Some("null".into()),
                Value::Bool(b) => Some(b.to_string()),
                Value::Number(n) => Some(number_to_string(n.as_f64()?)),
                Value::String(s) => Some(s.clone()),
                Value::Array(a) => a
                    .iter()
                    .map(|item| {
                        if item.is_null() || is_undefined(item) {
                            Some(String::new())
                        } else {
                            js_string(item)
                        }
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|parts| parts.join(",")),
                Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => {
                    Some("undefined".into())
                }
                Value::Object(_) => Some("[object Object]".into()),
            }
        }
        Some(Self {
            user_agent: js_string(user_agent)?,
            session_id: js_string(session_id)?,
            timestamp: js_string(timestamp)?,
            api_key: js_string(api_key)?,
        })
    }
}

/// Falsy `apiKey` returns `""` in the original; truthy non-string keys
/// throw before the payload is built. `from_json` has already coerced
/// plain-JSON arguments, so this only rejects wire-level non-strings.
fn falsy_json(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().is_none_or(|f| f == 0.0 || f.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Array(_) => false,
        Value::Object(o) => o.len() == 1 && o.contains_key("$undefined"),
    }
}

fn received_desc(v: &Value) -> Option<String> {
    match v {
        Value::Array(_) => Some("Received an instance of Array".into()),
        Value::Bool(b) => Some(format!("Received type boolean ({b})")),
        Value::Number(n) => Some(format!(
            "Received type number ({})",
            number_to_string(n.as_f64()?)
        )),
        Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => {
            Some("Received type undefined (undefined)".into())
        }
        Value::Object(_) => Some("Received an instance of Object".into()),
        _ => None,
    }
}

/// Replay-only variant: accepts the raw corpus arguments and reproduces
/// the original's falsy-key and `ERR_INVALID_ARG_TYPE` behavior.
pub fn signature_from_json(args: &[Value]) -> Result<Option<String>, String> {
    let Some(api_key) = args.get(3) else {
        return Ok(None);
    };
    if falsy_json(api_key) {
        return Ok(Some(String::new()));
    }
    if !matches!(api_key, Value::String(_)) {
        return Err(format!(
            "{HMAC_KEY_TYPE_ERROR} {}",
            received_desc(api_key).unwrap_or_else(|| "Received an instance of Object".into())
        ));
    }
    SignatureInput::from_json(args)
        .map(|input| Ok(Some(create_iflow_signature(&input))))
        .unwrap_or(Ok(None))
}

/// HMAC-SHA256 (RFC 2104), lowercase hex — key longer than one block is
/// first hashed (Node's `createHmac("sha256", key)` semantics).
fn hmac_sha256_hex(key: &[u8], msg: &[u8]) -> String {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        let digest = Sha256::digest(key);
        k[..32].copy_from_slice(&digest);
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

/// Port of `createIFlowSignature` (`iflow.js:29–35`).
///
/// An empty `api_key` returns `""` (the original's `if (!apiKey)`).
/// Otherwise the payload is `"<user_agent>:<session_id>:<timestamp>"`.
pub fn create_iflow_signature(input: &SignatureInput) -> String {
    if input.api_key.is_empty() {
        return String::new();
    }
    let payload = format!(
        "{}:{}:{}",
        input.user_agent, input.session_id, input.timestamp
    );
    hmac_sha256_hex(input.api_key.as_bytes(), payload.as_bytes())
}

/// Port of `transformRequest` (`iflow.js:99–105`).
///
/// `stream && body.messages && !body.stream_options` → insert
/// `{ include_usage: true }`. Plain-JSON truthiness; `null` body with
/// truthy `stream` reproduces the original's V8 property-access throw.
pub fn transform_request(body: Value, stream: bool) -> Result<Value, String> {
    if !stream {
        return Ok(body);
    }
    let messages = match &body {
        Value::Null => return Err(MESSAGES_TYPE_ERROR.into()),
        Value::Object(_) if is_undefined(&body) => {
            return Err("Cannot read properties of undefined (reading 'messages')".into());
        }
        Value::Object(o) => o.get("messages"),
        _ => None,
    };
    if !messages.is_some_and(js_truthy) {
        return Ok(body);
    }
    if body
        .as_object()
        .is_some_and(|o| o.get("stream_options").is_some_and(js_truthy))
    {
        return Ok(body);
    }
    // JSON.parse(JSON.stringify(body)) — the input is already JSON.
    let mut clone = body.clone();
    if let Value::Object(o) = &mut clone {
        let mut stream_options = Map::new();
        stream_options.insert("include_usage".into(), json!(true));
        o.insert("stream_options".into(), Value::Object(stream_options));
    }
    Ok(clone)
}

/// Replay helper: decode the corpus's `stream` marker and body, then
/// call [`transform_request`]. `None` means an unrepresentable wire
/// marker in an argument.
pub fn transform_request_from_json(args: &[Value]) -> Option<Result<Value, String>> {
    let [_, body, stream, _] = args else {
        return None;
    };
    if has_unsupported_marker(body) || has_unsupported_marker(stream) {
        return None;
    }
    let stream = match stream {
        Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => false,
        _ => js_truthy(stream),
    };
    let body = if is_undefined(body) {
        Value::Null
    } else {
        body.clone()
    };
    Some(transform_request(body, stream))
}

fn is_undefined(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

fn has_unsupported_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1
                && o.keys()
                    .next()
                    .is_some_and(|k| k.starts_with('$') && k != "$undefined")
            {
                return true;
            }
            o.values().any(has_unsupported_marker)
        }
        Value::Array(a) => a.iter().any(has_unsupported_marker),
        _ => false,
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => !is_undefined(v),
    }
}

fn number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if n == 0.0 {
        return "0".into();
    }
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        return (n as i64).to_string();
    }
    let json = serde_json::to_string(&n).unwrap_or_default();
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
    let exp = exponent + (int.len() - lead - 1) as i64;
    if (-6..21).contains(&exp) {
        let point = lead as i64 + exp;
        if point <= 0 {
            format!("{sign}0.{}{}", "0".repeat((-point) as usize), digits)
        } else if (point as usize) >= digits.len() {
            format!(
                "{sign}{}{}",
                digits,
                "0".repeat(point as usize - digits.len())
            )
        } else {
            let point = point as usize;
            format!("{sign}{}.{}", &digits[..point], &digits[point..])
        }
    } else {
        let mantissa = if digits.len() == 1 {
            digits.to_string()
        } else {
            format!("{}.{}", &digits[..1], &digits[1..])
        };
        format!("{sign}{mantissa}e{}{exp}", if exp >= 0 { "+" } else { "" })
    }
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
