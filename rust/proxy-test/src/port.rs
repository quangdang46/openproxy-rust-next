//! Pure cores ported from
//! `src/app/api/settings/proxy-test/route.js` (request shaping +
//! result/error response shaping); the probe itself stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Probe input (`route.js:8-12`): the three fields pass through
/// under exactly these keys (absent → null).
pub fn probe_input(body: &Value) -> Value {
    json!({
        "proxyUrl": body.get("proxyUrl").cloned().unwrap_or(Value::Null),
        "testUrl": body.get("testUrl").cloned().unwrap_or(Value::Null),
        "timeoutMs": body.get("timeoutMs").cloned().unwrap_or(Value::Null),
    })
}

/// Failure shaping (`route.js:17-20`): status is the numeric
/// result status else 500; error falls back to `"Proxy test failed"`.
pub fn failure_body(result: &Value) -> (u16, Value) {
    let status = result
        .get("status")
        .and_then(Value::as_u64)
        .map(|n| n as u16)
        .unwrap_or(500);
    let error = result
        .get("error")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Proxy test failed");
    (status, json!({"ok": false, "error": error}))
}

/// Catch shaping (`route.js:22-24`): `AbortError` → timeout text.
pub fn catch_body(name: Option<&str>, message: Option<&str>) -> Value {
    let error = if name == Some("AbortError") {
        "Proxy test timed out".to_string()
    } else {
        match message {
            Some(m) if !m.is_empty() => m.to_string(),
            _ => "Proxy test failed".to_string(),
        }
    };
    json!({"ok": false, "error": error})
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (network probe) stays JS".to_string())
}
