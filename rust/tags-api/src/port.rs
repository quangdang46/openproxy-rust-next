//! Pure helpers ported from `src/app/api/tags/route.js` (the CORS
//! header set and the GET body shape); the `ollamaModels` config data
//! and the `Response` construction stay JS.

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

/// GET body (`route.js:14`): the `ollamaModels` config passed through
/// as JSON text.
pub fn get_body(ollama_models: &Value) -> String {
    ollama_models.to_string()
}

/// GET headers (`route.js:15`): `Content-Type: application/json` merged
/// with `CORS_HEADERS`.
pub fn get_headers() -> Map<String, Value> {
    let mut h = Map::new();
    h.insert("Content-Type".into(), json!("application/json"));
    h.extend(cors_headers());
    h
}

/// OPTIONS handler — stays JS (bare Response).
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// GET handler — stays JS (Response over the ollamaModels config).
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler stays JS".to_string())
}
