//! Pure core ported from `src/app/api/v1/videos/[id]/route.js:3` (OPTIONS CORS headers);
//! GET delegates to `handleVideoGet` (provider IO) — IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// CORS headers (GET, OPTIONS).
pub fn cors_headers() -> Value {
    json!({
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Allow-Methods": "GET, OPTIONS",
        "Access-Control-Allow-Headers": "*",
    })
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: GET route handler (video status IO) stays JS".to_string())
}
