//! Pure input normalisation ported from
//! `src/app/api/oauth/zed/import/route.js` (`POST` head); the
//! upstream validation/save IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

fn trim_str(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// POST input shaping (`route.js:18-21`): `accessToken` (string,
/// trimmed), `userId` (`String(userId).trim()`), `systemId`
/// (trimmed string or the caller-supplied `randomUUID()` fallback).
pub fn normalize_import_input(body: &Value, uuid_fallback: &str) -> Value {
    let access_token = trim_str(body.get("accessToken"));
    let user_id = match body.get("userId") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => "[object Object]".to_string(),
    };
    let system_id = match body.get("systemId") {
        Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        _ => uuid_fallback.to_string(),
    };
    json!({"accessToken": access_token, "userId": user_id, "systemId": system_id})
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (network IO) stays JS".to_string())
}
