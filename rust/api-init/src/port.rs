//! Pure helpers ported from `src/app/api/init/route.js` (the literal
//! response body and status); the `Response` construction stays JS.
//! The route has no body validation — `GET` ignores the request.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Response body (`route.js:3`).
pub fn initialized_body() -> &'static str {
    "Initialized"
}

/// Response status (`route.js:3`).
pub fn initialized_status() -> u16 {
    200
}

/// GET handler — stays JS (Response).
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler stays JS".to_string())
}
