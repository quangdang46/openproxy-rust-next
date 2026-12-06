//! Pure cores ported from `src/app/api/pxpipe/restart/route.js`
//! (catch body only — success is the live status passthrough);
//! unload/load/status IO stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Catch body (`route.js:14`): `error.code || null`.
pub fn error_body(message: &str, code: Option<&str>) -> (u16, Value) {
    (500, json!({"error": message, "code": code.map(|c| json!(c)).unwrap_or(Value::Null)}))
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (module reload IO) stays JS".to_string())
}
