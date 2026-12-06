//! Expectations from `route.js:8-11`.

use auth_logout::{logout_cache_control, logout_success, EXTRA_COOKIES_TO_DELETE};
use serde_json::json;

#[test]
fn cookies_cleared() {
    // route.js:8-10
    assert_eq!(
        EXTRA_COOKIES_TO_DELETE,
        ["oidc_state", "oidc_nonce", "oidc_code_verifier"]
    );
}

#[test]
fn success_response_no_store() {
    // route.js:11
    assert_eq!(logout_success(), json!({"success": true}));
    assert_eq!(logout_cache_control(), "no-store");
}
