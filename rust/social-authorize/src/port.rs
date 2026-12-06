//! Pure validation ported from
//! `src/app/api/oauth/kiro/social-authorize/route.js`; PKCE
//! generation and URL building (`KiroService`) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Provider guard (`route.js:16-21`): `"google"`/`"github"` only.
pub fn validate_provider(provider: Option<&str>) -> Result<String, Value> {
    match provider {
        Some("google") | Some("github") => Ok(provider.unwrap().to_string()),
        _ => Err(json!({"error": "Invalid provider. Use 'google' or 'github'", "status": 400})),
    }
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (PKCE + URL IO) stays JS".to_string())
}
