//! Pure core ported from `src/app/api/v1/search/route.js`
//! (OPTIONS CORS headers); POST delegates to the search pipeline —
//! provider IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// CORS headers (`route.js:9-11`).
pub fn cors_headers() -> Value {
    json!({
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Allow-Methods": "POST, OPTIONS",
        "Access-Control-Allow-Headers": "*",
    })
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (search IO) stays JS".to_string())
}
