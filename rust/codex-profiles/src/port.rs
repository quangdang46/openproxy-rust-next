//! Pure helpers ported from
//! `src/app/api/cli-tools/codex-profiles/route.js`
//! (`isValidProfileName`, `isValidModel`); GET/POST/DELETE
//! handlers (fs IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `isValidProfileName(name)` (`route.js:10`):
/// `/^[a-zA-Z0-9_-]+$/`, length ≤ 64, not `"config"` (any case).
pub fn is_valid_profile_name(name: &Value) -> bool {
    let Some(s) = name.as_str() else {
        return false;
    };
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && !s.eq_ignore_ascii_case("config")
        // JS `.length` counts UTF-16 units; the ASCII gate above
        // makes the byte count equal for every passing string.
}

/// `isValidModel(model)` (`route.js:14`): non-blank trimmed,
/// length ≤ 256, no CR/LF/quote.
pub fn is_valid_model(model: &Value) -> bool {
    let Some(s) = model.as_str() else {
        return false;
    };
    !s.trim().is_empty() && s.chars().count() <= 256 && !s.bytes().any(|b| matches!(b, b'\r' | b'\n' | b'"'))
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
