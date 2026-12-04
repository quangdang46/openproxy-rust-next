//! Typed unit tests for token-refresh-providers.

use serde_json::json;
use token_refresh_providers::{classify_o_auth_refresh_error, refresh_zed_token};

#[test]
fn classify_defaults() {
    let r = classify_o_auth_refresh_error(None, None);
    assert_eq!(r["status"], json!(0));
    assert_eq!(r["code"], json!(""));
    assert_eq!(r["description"], json!(""));
    assert_eq!(r["permanent"], json!(false));
}

#[test]
fn classify_permanent_markers() {
    for body in [
        r#"{"error":{"code":"invalid_grant"}}"#,
        r#"{"error_description":"refresh_token_expired"}"#,
        r#"{"message":"Refresh_Token_Reused here"}"#,
    ] {
        let r = classify_o_auth_refresh_error(Some(body), Some(400.0));
        assert_eq!(r["permanent"], json!(true), "{body}");
        assert_eq!(r["status"], json!(400));
    }
    let r = classify_o_auth_refresh_error(Some("not json"), Some(500.0));
    assert_eq!(r["permanent"], json!(false));
    assert_eq!(r["description"], json!("not json"));
}

#[test]
fn classify_code_precedence() {
    // error.code wins over error itself and error_code.
    let r = classify_o_auth_refresh_error(
        Some(r#"{"error":{"code":"e1"},"error_code":"e2"}"#),
        None,
    );
    assert_eq!(r["code"], json!("e1"));
    // No error.code → the error object itself is the code.
    let r = classify_o_auth_refresh_error(Some(r#"{"error":{"x":1}}"#), None);
    assert_eq!(r["code"], json!({"x": 1}));
    // Only error_code.
    let r = classify_o_auth_refresh_error(Some(r#"{"error_code":"e2"}"#), None);
    assert_eq!(r["code"], json!("e2"));
}

#[test]
fn refresh_zed_token_is_null() {
    assert_eq!(refresh_zed_token(), json!(null));
}
