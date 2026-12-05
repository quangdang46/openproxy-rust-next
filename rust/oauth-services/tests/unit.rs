//! Typed unit tests for oauth-services.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use oauth_services::{build_kimchi_auth_url, decode_id_token_email, validate_o_auth_endpoint};
use serde_json::json;

fn jwt(payload: &serde_json::Value) -> String {
    let body = URL_SAFE_NO_PAD.encode(serde_json::to_vec(payload).unwrap());
    format!("h.{body}.s")
}

#[test]
fn kimchi_auth_url_encodes() {
    let u = build_kimchi_auth_url(&json!("http://localhost:3000/cb"), &json!("st ate"));
    assert_eq!(
        u,
        "https://app.kimchi.dev/cli-auth?callback=http%3A%2F%2Flocalhost%3A3000%2Fcb&state=st+ate"
    );
    // ToString coercion of non-strings.
    let u = build_kimchi_auth_url(&json!(null), &json!({"a": "b"}));
    assert!(u.contains("callback=null"));
    assert!(u.contains("state=%5Bobject+Object%5D"));
}

#[test]
fn validate_endpoint_rules() {
    assert_eq!(
        validate_o_auth_endpoint(&json!(" https://x.ai/v1 "), &json!("issuer")).unwrap(),
        "https://x.ai/v1"
    );
    assert_eq!(
        validate_o_auth_endpoint(&json!("https://sub.x.ai"), &json!("f")).unwrap(),
        "https://sub.x.ai"
    );
    for (url, frag) in [
        ("", "is empty"),
        ("not a url", "is invalid: Invalid URL"),
        ("http://x.ai", "must use https"),
        ("https://evil.com", "is not on x.ai"),
        ("https://x.ai.evil.com", "is not on x.ai"),
    ] {
        let err = validate_o_auth_endpoint(&json!(url), &json!("f")).unwrap_err();
        assert!(err.contains(frag), "{url}: {err}");
    }
}

#[test]
fn decode_email_precedence() {
    let t = jwt(&json!({"sub": "s1", "preferred_username": "p1", "email": "e@x"}));
    assert_eq!(decode_id_token_email(&t), Some(json!("e@x")));
    let t = jwt(&json!({"sub": "s1", "preferred_username": "p1"}));
    assert_eq!(decode_id_token_email(&t), Some(json!("p1")));
    let t = jwt(&json!({"sub": "s1"}));
    assert_eq!(decode_id_token_email(&t), Some(json!("s1")));
    let t = jwt(&json!({"email": ""}));
    assert_eq!(decode_id_token_email(&t), None);
    assert_eq!(decode_id_token_email("x"), None);
    assert_eq!(decode_id_token_email("a.b"), None);
}
