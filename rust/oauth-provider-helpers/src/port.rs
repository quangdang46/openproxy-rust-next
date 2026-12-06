//! The Rust port of `src/lib/oauth/providerHelpers.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value};

const BASE64_BLOCK_SIZE: usize = 4;

fn undef() -> Value {
    js_bridge::js::undefined()
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !is_undef(v),
    }
}

/// JS `String(x || "")` for the endpoint validator's rawUrl.
fn js_string(v: &Value) -> String {
    if !js_truthy(v) {
        return String::new();
    }
    js_to_string(v)
}

fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

/// Node's `Buffer.from(str, "base64")` is lenient: it ignores characters
/// outside the alphabet and tolerates missing padding. Emulate that, then
/// decode as UTF-8 (lossy like Buffer's toString("utf8") on bad input —
/// actually Buffer keeps invalid bytes; from_utf8_lossy is close enough for
/// the JSON.parse step which will fail either way on garbage).
fn b64_decode_lenient(input: &str) -> Option<Vec<u8>> {
    let filtered: String = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    // JS base64 accepts '-'/'_' only after the caller's base64url→base64
    // replacement; '=' padding is stripped then re-added below.
    let body: String = filtered.chars().filter(|c| *c != '=').collect();
    let pad = (BASE64_BLOCK_SIZE - (body.len() % BASE64_BLOCK_SIZE)) % BASE64_BLOCK_SIZE;
    let padded = format!("{body}{}", "=".repeat(pad));
    STANDARD.decode(padded.as_bytes()).ok()
}

/// Shared JWT payload decode. Returns Ok(None) where JS returns null/undefined,
/// Ok(Some(v)) for a parsed payload.
fn decode_jwt_parts(jwt: &Value) -> Option<Value> {
    let s = jwt.as_str()?;
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let b64 = parts[1].replace('-', "+").replace('_', "/");
    let bytes = b64_decode_lenient(&b64)?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str::<Value>(&text).ok()
}

/// `payload.email || payload.preferred_username || payload.sub || undefined`
fn email_or_sub(payload: &Value) -> Value {
    for key in ["email", "preferred_username", "sub"] {
        if let Some(v) = prop(payload, key)
            && js_truthy(v)
        {
            return v.clone();
        }
    }
    undef()
}

/// Port of `extractCodexAccountInfo` (`src/lib/oauth/providerHelpers.js:73`).
pub fn extract_codex_account_info(id_token: Value) -> Result<Value, String> {
    let payload = match decode_jwt_parts(&id_token) {
        Some(p) if js_truthy(&p) => p,
        _ => {
            return Ok(Value::Object(Map::new()));
        }
    };
    // `payload["https://api.openai.com/auth"] || {}`
    let auth_key = "https://api.openai.com/auth";
    let chatgpt = match prop(&payload, auth_key) {
        Some(v) if js_truthy(v) => v.clone(),
        _ => Value::Object(Map::new()),
    };
    // `chatgpt.chatgpt_account_id || payload.account_id` — chatgpt may be a
    // non-object; prop() yields None there, matching JS undefined access.
    let account_id = match prop(&chatgpt, "chatgpt_account_id") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => prop(&payload, "account_id").cloned().unwrap_or_else(undef),
    };
    let plan_type = match prop(&chatgpt, "chatgpt_plan_type") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => prop(&payload, "plan_type").cloned().unwrap_or_else(undef),
    };
    let mut out = Map::new();
    out.insert(
        "email".to_string(),
        prop(&payload, "email").cloned().unwrap_or_else(undef),
    );
    out.insert("chatgptAccountId".to_string(), account_id);
    out.insert("chatgptPlanType".to_string(), plan_type);
    Ok(Value::Object(out))
}

/// Port of `validateXaiOAuthEndpoint` (`src/lib/oauth/providerHelpers.js:3`).
pub fn validate_xai_o_auth_endpoint(raw_url: Value, field: Value) -> Result<Value, String> {
    let value = js_string(&raw_url);
    let value = value.trim().to_string();
    let field_str = js_to_string(&field);
    if value.is_empty() {
        return Err(format!("xai discovery {field_str} is empty"));
    }
    let parsed = match url::Url::parse(&value) {
        Ok(u) => u,
        Err(_) => {
            return Err(format!("xai discovery {field_str} is invalid: Invalid URL"));
        }
    };
    if parsed.scheme() != "https" {
        return Err(format!("xai discovery {field_str} must use https: {value}"));
    }
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    let host = host.trim().to_string();
    if host != "x.ai" && !host.ends_with(".x.ai") {
        return Err(format!(
            "xai discovery {field_str} host {host} is not on x.ai"
        ));
    }
    Ok(Value::String(value))
}

/// Port of `decodeXaiIdTokenEmail` (`src/lib/oauth/providerHelpers.js:18`).
pub fn decode_xai_id_token_email(id_token: Value) -> Result<Value, String> {
    let Some(s) = id_token.as_str() else {
        return Ok(undef());
    };
    if s.is_empty() {
        return Ok(undef());
    }
    match decode_jwt_parts(&id_token) {
        Some(payload) => Ok(email_or_sub(&payload)),
        None => Ok(undef()),
    }
}

/// Port of `decodeJwtPayload` (`src/lib/oauth/providerHelpers.js:33`).
pub fn decode_jwt_payload(jwt: Value) -> Result<Value, String> {
    // `if (!jwt || typeof jwt !== "string") return null`
    let ok = match &jwt {
        Value::String(s) => !s.is_empty(),
        _ => false,
    };
    if !ok {
        return Ok(Value::Null);
    }
    match decode_jwt_parts(&jwt) {
        Some(p) => Ok(p),
        None => Ok(Value::Null),
    }
}

/// Port of `extractEmailFromAccessToken` (`src/lib/oauth/providerHelpers.js:47`).
pub fn extract_email_from_access_token(access_token: Value) -> Result<Value, String> {
    let payload = decode_jwt_parts(&access_token);
    match payload {
        Some(p) if js_truthy(&p) => Ok(email_or_sub(&p)),
        _ => Ok(undef()),
    }
}
