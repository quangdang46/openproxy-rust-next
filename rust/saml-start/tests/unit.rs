use saml_start::{error_redirect, get_saml_base_url, not_configured_redirect, state_cookie_options, trim_trailing_slashes};
use serde_json::json;

#[test]
fn trim() {
    assert_eq!(trim_trailing_slashes("http://x///"), "http://x");
    assert_eq!(trim_trailing_slashes(""), "");
}

#[test]
fn base_url_priority() {
    // env beats settings
    assert_eq!(get_saml_base_url("https://set/", Some("https://env/"), None, None, None, None, None, None), "https://env");
    // settings when no env
    assert_eq!(get_saml_base_url("  https://set/  ", None, None, None, None, None, None, None), "https://set");
    // NEXT_PUBLIC alone
    assert_eq!(get_saml_base_url("", None, Some("https://np/"), None, None, None, None, None), "https://np");
    // forwarded host+proto
    assert_eq!(get_saml_base_url("", None, None, Some("https:"), Some("h:1"), None, None, None), "https://h:1");
    // request origin
    assert_eq!(get_saml_base_url("", None, None, None, None, None, Some("http://o:9/"), None), "http://o:9");
    // fallback
    assert_eq!(get_saml_base_url("", None, None, None, None, None, None, None), "http://localhost:20128");
}

#[test]
fn redirects_and_cookie() {
    assert_eq!(not_configured_redirect("http://o/"), "http://o/login?error=saml_not_configured");
    assert_eq!(error_redirect("http://o", Some("bad thing")), "http://o/login?error=bad%20thing");
    assert_eq!(error_redirect("http://o", None), "http://o/login?error=saml_start_failed");
    assert_eq!(state_cookie_options(true), json!({"httpOnly": true, "secure": true, "sameSite": "lax", "path": "/", "maxAge": 600}));
}
