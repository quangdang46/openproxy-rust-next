//! Pure core of `src/app/api/auth/logout/route.js`: the cookie
//! names cleared (`route.js:8-10`, plus the dashboard cookie via
//! `clearDashboardAuthCookie`, a JS-side helper) and the
//! no-store success response (`route.js:11`). Cookie mutation
//! itself is framework IO and stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Extra cookies deleted after the dashboard-auth clear
/// (`route.js:8-10`).
pub const EXTRA_COOKIES_TO_DELETE: [&str; 3] =
    ["oidc_state", "oidc_nonce", "oidc_code_verifier"];

/// Success body (`route.js:11`).
pub fn logout_success() -> Value {
    json!({"success": true})
}

/// `Cache-Control` header for the logout response (`route.js:11`).
pub fn logout_cache_control() -> &'static str {
    "no-store"
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (cookie IO) stays JS".to_string())
}
