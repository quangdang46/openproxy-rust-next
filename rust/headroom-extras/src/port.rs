//! Pure cores ported from `src/app/api/headroom/extras/route.js`
//! (`?log=1` mode check, extras body shaping, error-code → HTTP
//! status mapping); install/uninstall process IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `HEADROOM_COMPRESSION_EXTRAS = ["code", "ml"]` (`detect.js:9`).
pub const HEADROOM_COMPRESSION_EXTRAS: &[&str] = &["code", "ml"];

/// `?log=1` test (`route.js:10`): exact string `"1"`.
pub fn is_log_mode(log_param: Option<&str>) -> bool {
    log_param == Some("1")
}

/// POST/DELETE body shaping (`route.js:25,37`):
/// `Array.isArray(body?.extras) ? body.extras : []`.
pub fn requested_extras(body: &Value) -> Vec<Value> {
    match body.get("extras") {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

/// POST error mapping (`route.js:30`): NOT_INSTALLED/NO_PYTHON → 400.
pub fn post_error_status(code: Option<&str>) -> u16 {
    match code {
        Some("NOT_INSTALLED") | Some("NO_PYTHON") => 400,
        _ => 500,
    }
}

/// DELETE error mapping (`route.js:42`): NO_PYTHON/INVALID_EXTRAS → 400.
pub fn delete_error_status(code: Option<&str>) -> u16 {
    match code {
        Some("NO_PYTHON") | Some("INVALID_EXTRAS") => 400,
        _ => 500,
    }
}

/// Error envelope `{error, code: code || null}` (`route.js:31,43`).
pub fn error_envelope(message: &str, code: Option<&str>) -> Value {
    json!({"error": message, "code": code})
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (process IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (process IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: DELETE route handler (process IO) stays JS".to_string())
}
