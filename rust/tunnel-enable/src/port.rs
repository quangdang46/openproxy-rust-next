//! Pure cores ported from `src/app/api/tunnel/enable/route.js`
//! (catch body + the DNS-warmup delay constant);
//! `enableTunnel()`, the monitor reconfigure and the 8s wait stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
/// `DNS_WARMUP_DELAY_MS` (`route.js:6`).
pub const DNS_WARMUP_DELAY_MS: i64 = 8000;

/// Catch body (`route.js:19`).
pub fn error_body(message: &str) -> (u16, Value) {
    (500, json!({"error": message}))
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (tunnel IO) stays JS".to_string())
}
