//! Typed tests; expectations pinned to `cases.jsonl` rows.

use lib_auth::{build_oidc_authorization_url, format_x509_certificate, is_oidc_configured, is_saml_configured, pick_oidc_display_name, pick_oidc_email, pick_saml_display_name, pick_saml_email};
use serde_json::json;

#[test]
fn oidc_defaults() {
    // Corpus rows: isOidcConfigured(0) -> false; pickOidcDisplayName(["a",1]) -> "OIDC user";
    // pickOidcEmail({}) -> ""
    assert_eq!(is_oidc_configured(&json!(0)).unwrap(), json!(false));
    assert_eq!(pick_oidc_display_name(&json!(["a", 1])).unwrap(), json!("OIDC user"));
    assert_eq!(pick_oidc_email(&json!({})).unwrap(), json!(""));
}

#[test]
fn oidc_url_invalid_input_errors() {
    // Corpus row: buildOidcAuthorizationUrl({a:b}) -> "Invalid URL"
    let err = build_oidc_authorization_url(&json!({"a": "b"})).unwrap_err();
    assert!(err.contains("Invalid URL"), "err={err}");
}

#[test]
fn saml_and_cert_defaults() {
    // Corpus rows: isSamlConfigured(["a",1]) -> false; pickSamlEmail(["a",1],{a:b}) -> "";
    // pickSamlDisplayName("x", $undefined) -> ""; formatX509Certificate(emoji) -> ""
    assert!(!is_saml_configured(&json!(["a", 1])).unwrap());
    assert_eq!(pick_saml_email(&json!(["a", 1]), &json!({"a": "b"})).unwrap(), json!(""));
    assert_eq!(pick_saml_display_name(&json!("x"), &json!({"$undefined": true})).unwrap(), json!(""));
    assert_eq!(format_x509_certificate("😀".into()).unwrap(), "");
}
