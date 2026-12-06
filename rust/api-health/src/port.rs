//! Pure helpers ported from `src/app/api/health/route.js` (the CORS
//! header set, the `{ ok: true }` body and the OPTIONS status); the
//! `NextResponse` construction stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `CORS_HEADERS` (`route.js:3-7`).
pub fn cors_headers() -> Map<String, Value> {
    let mut h = Map::new();
    h.insert("Access-Control-Allow-Origin".into(), json!("*"));
    h.insert("Access-Control-Allow-Methods".into(), json!("GET, OPTIONS"));
    h.insert("Access-Control-Allow-Headers".into(), json!("*"));
    h
}

/// GET body (`route.js:10`).
pub fn health_body() -> Value {
    json!({ "ok": true })
}

/// OPTIONS status (`route.js:14`).
pub fn options_status() -> u16 {
    204
}

/// GET handler — stays JS (NextResponse).
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler stays JS".to_string())
}

/// OPTIONS handler — stays JS (NextResponse).
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}
