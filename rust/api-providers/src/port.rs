//! Pure helpers ported from `src/app/api/providers/route.js`
//! (`normalizeProxyConfig`, `normalizeProxyPoolId`); GET/POST
//! handlers (DB IO) stay JS. `normalizeProxyPoolId`'s DB lookup
//! (`getProxyPoolById`) is left to the JS side: the port splits it
//! into a pure pre-check and a found/not-found verdict.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `normalizeProxyConfig(body)` (`route.js:16`). Returns either
/// `{"error": ...}` or the normalised config object.
pub fn normalize_proxy_config(body: &Value) -> Value {
    let enabled = body.get("connectionProxyEnabled") == Some(&Value::Bool(true));
    let url = body
        .get("connectionProxyUrl")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let no_proxy = body
        .get("connectionNoProxy")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();

    if enabled && url.is_empty() {
        return json!({"error": "Connection proxy URL is required when connection proxy is enabled"});
    }
    json!({
        "connectionProxyEnabled": enabled,
        "connectionProxyUrl": url,
        "connectionNoProxy": no_proxy,
    })
}

/// `normalizeProxyPoolId` sentinels (`route.js:32`): `undefined`,
/// `null`, `""`, `"__none__"` all normalise to a null pool id.
pub fn proxy_pool_sentinel(id: Option<&Value>) -> Option<Value> {
    match id {
        None | Some(Value::Null) => Some(Value::Null),
        Some(Value::String(s)) if s.is_empty() || s == "__none__" => Some(Value::Null),
        _ => None,
    }
}

/// Pure half of `normalizeProxyPoolId` (`route.js:32`): trims the
/// id via JS `String()` coercion. `None` means the JS side must do
/// the `getProxyPoolById` lookup; whitespace-only trims to null.
pub fn normalize_proxy_pool_id(id: Option<&Value>) -> Option<String> {
    if proxy_pool_sentinel(id).is_some() {
        return None;
    }
    let v = id?;
    let s = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => return None,
    };
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
