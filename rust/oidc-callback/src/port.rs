//! Pure helper ported from
//! `src/app/api/auth/oidc/callback/route.js`
//! (`clearOidcCookies`); the GET handler (OIDC exchange IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Cookie names deleted by `clearOidcCookies` (`route.js:14`).
pub const OIDC_COOKIE_NAMES: &[&str] = &["oidc_state", "oidc_nonce", "oidc_code_verifier"];

/// `clearOidcCookies(cookieStore)`: returns the names the JS
/// `cookieStore.delete(...)` calls would remove, in order.
pub fn clear_oidc_cookies() -> Vec<&'static str> {
    OIDC_COOKIE_NAMES.to_vec()
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (OIDC IO) stays JS".to_string())
}
