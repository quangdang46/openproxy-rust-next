//! Pure helpers ported from `src/app/api/auth/saml/metadata/route.js`
//! (the error XML string and the response header sets); the settings
//! read and `generateSamlMetadata` (samlify SP metadata generation,
//! `src/lib/auth/saml.js:169-172`) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// Success headers (`route.js:12-15`).
pub fn success_headers() -> Map<String, Value> {
    let mut h = Map::new();
    h.insert("Content-Type".into(), json!("application/xml"));
    h.insert("Cache-Control".into(), json!("no-cache"));
    h
}

/// Error headers (`route.js:20-22`).
pub fn error_headers() -> Map<String, Value> {
    let mut h = Map::new();
    h.insert("Content-Type".into(), json!("application/xml"));
    h
}

/// Error XML body (`route.js:18`): the error message, or
/// `"Failed to generate metadata"` when empty.
pub fn error_body(message: &str) -> String {
    let msg = if message.is_empty() { "Failed to generate metadata" } else { message };
    format!("<?xml version=\"1.0\"?><Error>{msg}</Error>")
}

/// GET handler — stays JS (settings DB read + samlify metadata generation).
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}
