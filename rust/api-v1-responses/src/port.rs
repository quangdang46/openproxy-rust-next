//! Pure core ported from `src/app/api/v1/responses/route.js:13` (OPTIONS CORS headers);
//! POST runs the chat pipeline — IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// CORS headers (GET, POST, OPTIONS).
pub fn cors_headers() -> Value {
    json!({
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
        "Access-Control-Allow-Headers": "*",
    })
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}
