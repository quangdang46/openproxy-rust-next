//! Expectations from `route.js:14-18`.

use oidc_callback::clear_oidc_cookies;

#[test]
fn deleted_cookie_names() {
    assert_eq!(clear_oidc_cookies(), vec!["oidc_state", "oidc_nonce", "oidc_code_verifier"]);
}
