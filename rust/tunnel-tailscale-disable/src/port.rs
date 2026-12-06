//! Pure cores ported from
//! `src/app/api/tunnel/tailscale-disable/route.js` (catch body);
//! `disableTailscale()` and the monitor reconfigure stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
/// Catch body (`route.js:14`).
pub fn error_body(message: &str) -> (u16, Value) {
    (500, json!({"error": message}))
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (tailscale IO) stays JS".to_string())
}
