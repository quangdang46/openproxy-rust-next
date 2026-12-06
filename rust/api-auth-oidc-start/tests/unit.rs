use api_auth_oidc_start::{cookie_options, error_redirect, get_public_origin, not_configured_redirect, START_COOKIES};
use serde_json::json;

#[test]
fn origin_priority() {
    assert_eq!(get_public_origin(Some("https://env/"), None, None, None, None, None, None).unwrap(), "https://env");
    assert_eq!(get_public_origin(None, None, Some("https:"), None, Some("h"), None, None).unwrap(), "https://h");
    assert_eq!(get_public_origin(None, None, None, None, None, Some("http://o/"), None).unwrap(), "http://o");
    assert!(get_public_origin(None, None, None, None, None, None, None).is_none());
}

#[test]
fn redirects_and_cookie() {
    assert_eq!(not_configured_redirect("http://o/"), "http://o/login?error=oidc_not_configured");
    assert_eq!(error_redirect("http://o", Some("x y")), "http://o/login?error=x%20y");
    assert_eq!(error_redirect("http://o", None), "http://o/login?error=oidc_start_failed");
    assert_eq!(cookie_options(false), json!({"httpOnly": true, "secure": false, "sameSite": "lax", "path": "/", "maxAge": 600}));
    assert_eq!(START_COOKIES, ["oidc_state", "oidc_nonce", "oidc_code_verifier"]);
}
