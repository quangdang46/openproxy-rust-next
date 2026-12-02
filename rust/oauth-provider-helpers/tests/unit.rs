//! Typed domain tests for the oauth provider helpers.

use base64::Engine;
use providerhelpers_rs::{
    CodexAccountInfo, decode_jwt_payload, decode_xai_id_token_email,
    extract_codex_account_info, extract_email_from_access_token,
    validate_xai_o_auth_endpoint,
};
use serde_json::json;

/// Build a JWT `h.<base64url(payload)>.<sig>` (signature unused).
fn jwt(payload: &serde_json::Value) -> String {
    let body = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(payload).unwrap());
    format!("header.{body}.signature")
}

#[test]
fn decode_jwt_payload_roundtrip() {
    let token = jwt(&json!({"sub": "u1", "email": "a@b.c"}));
    let p = decode_jwt_payload(&token).unwrap();
    assert_eq!(p["sub"], json!("u1"));
    assert_eq!(p["email"], json!("a@b.c"));
}

#[test]
fn decode_jwt_payload_rejects_bad_tokens() {
    assert_eq!(decode_jwt_payload(""), None);
    assert_eq!(decode_jwt_payload("not-a-jwt"), None);
    assert_eq!(decode_jwt_payload("a.b"), None);
    assert_eq!(decode_jwt_payload("a.b.c.d"), None);
    // payload segment not JSON / not base64-decodable to JSON.
    assert_eq!(decode_jwt_payload("a.!!!.c"), None);
    let bad = jwt(&json!("just a string")); // valid JSON string payload
    assert_eq!(decode_jwt_payload(&bad), Some(json!("just a string")));
}

#[test]
fn lenient_base64_and_base64url() {
    // base64url alphabet (- _) and missing padding both decode.
    let payload = json!({"email": "x@y.z"});
    let body = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(br#"{"email":"x@y.z"}"#);
    let token = format!("h.{body}.s");
    assert_eq!(
        decode_xai_id_token_email(&token),
        Some(json!("x@y.z"))
    );
}

#[test]
fn email_claim_priority() {
    let token = jwt(&json!({
        "email": "e@x", "preferred_username": "p@x", "sub": "s"
    }));
    assert_eq!(decode_xai_id_token_email(&token), Some(json!("e@x")));

    let token = jwt(&json!({"preferred_username": "p@x", "sub": "s"}));
    assert_eq!(decode_xai_id_token_email(&token), Some(json!("p@x")));

    let token = jwt(&json!({"sub": "s"}));
    assert_eq!(decode_xai_id_token_email(&token), Some(json!("s")));

    // falsy claims are skipped by `||`.
    let token = jwt(&json!({"email": "", "preferred_username": "p@x"}));
    assert_eq!(decode_xai_id_token_email(&token), Some(json!("p@x")));

    let token = jwt(&json!({"email": 0, "sub": "s"}));
    assert_eq!(decode_xai_id_token_email(&token), Some(json!("s")));

    // no claims / undecodable → None (JS undefined).
    assert_eq!(decode_xai_id_token_email("bad"), None);
    assert_eq!(decode_xai_id_token_email(""), None);
    assert_eq!(
        decode_xai_id_token_email(&jwt(&json!({"foo": 1}))),
        None
    );
}

#[test]
fn extract_email_from_access_token_falsy_payload() {
    // decoded-but-falsy payloads → undefined (JS `!payload`).
    assert_eq!(extract_email_from_access_token("bad"), None);
    // `0` parses to a falsy payload.
    let zero = format!(
        "h.{}.s",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b"0")
    );
    assert_eq!(extract_email_from_access_token(&zero), None);

    let token = jwt(&json!({"email": "a@b.c"}));
    assert_eq!(
        extract_email_from_access_token(&token),
        Some(json!("a@b.c"))
    );
}

#[test]
fn codex_account_info_full() {
    let token = jwt(&json!({
        "email": "u@x",
        "account_id": "acc-1",
        "plan_type": "pro",
        "https://api.openai.com/auth": {
            "chatgpt_account_id": "chat-1",
            "chatgpt_plan_type": "team"
        }
    }));
    let info = extract_codex_account_info(&token);
    assert_eq!(info.email, Some(json!("u@x")));
    assert_eq!(info.chatgpt_account_id, Some(json!("chat-1")));
    assert_eq!(info.chatgpt_plan_type, Some(json!("team")));
    let v = info.to_value();
    assert_eq!(v["chatgptAccountId"], json!("chat-1"));
}

#[test]
fn codex_account_info_fallbacks_and_empty() {
    // no auth block → payload-level fallbacks.
    let token = jwt(&json!({"account_id": "acc", "plan_type": "pro"}));
    let info = extract_codex_account_info(&token);
    assert_eq!(info.chatgpt_account_id, Some(json!("acc")));
    assert_eq!(info.chatgpt_plan_type, Some(json!("pro")));
    assert_eq!(info.email, None);

    // undecodable / empty token → {} (all None).
    assert_eq!(extract_codex_account_info("bad"), CodexAccountInfo::default());
    assert_eq!(extract_codex_account_info(""), CodexAccountInfo::default());

    // falsy chatgpt props fall through to payload props.
    let token = jwt(&json!({
        "account_id": "acc",
        "https://api.openai.com/auth": {"chatgpt_account_id": ""}
    }));
    let info = extract_codex_account_info(&token);
    assert_eq!(info.chatgpt_account_id, Some(json!("acc")));
}

#[test]
fn codex_email_is_verbatim_not_truthy_filtered() {
    // `email: payload.email` keeps falsy values (0, "", null) verbatim.
    let token = jwt(&json!({"email": 0}));
    let info = extract_codex_account_info(&token);
    assert_eq!(info.email, Some(json!(0)));
    assert_eq!(info.to_value()["email"], json!(0));
}

#[test]
fn validate_xai_endpoint_accepts_xai_https() {
    assert_eq!(
        validate_xai_o_auth_endpoint("https://x.ai/path", "issuer").unwrap(),
        "https://x.ai/path"
    );
    assert_eq!(
        validate_xai_o_auth_endpoint("https://sub.x.ai/", "issuer").unwrap(),
        "https://sub.x.ai/"
    );
    // trims JS-whitespace incl. U+FEFF.
    assert_eq!(
        validate_xai_o_auth_endpoint("\u{feff} https://x.ai \u{a0}", "f").unwrap(),
        "https://x.ai"
    );
}

#[test]
fn validate_xai_endpoint_rejects() {
    assert_eq!(
        validate_xai_o_auth_endpoint("", "issuer"),
        Err("xai discovery issuer is empty".to_string())
    );
    assert_eq!(
        validate_xai_o_auth_endpoint("   ", "issuer"),
        Err("xai discovery issuer is empty".to_string())
    );
    assert_eq!(
        validate_xai_o_auth_endpoint("not a url", "f"),
        Err("xai discovery f is invalid: Invalid URL".to_string())
    );
    assert_eq!(
        validate_xai_o_auth_endpoint("http://x.ai", "f"),
        Err("xai discovery f must use https: http://x.ai".to_string())
    );
    assert_eq!(
        validate_xai_o_auth_endpoint("https://evil.com", "f"),
        Err("xai discovery f host evil.com is not on x.ai".to_string())
    );
    // "notx.ai" must not match the ".x.ai" suffix rule.
    assert_eq!(
        validate_xai_o_auth_endpoint("https://notx.ai", "f"),
        Err("xai discovery f host notx.ai is not on x.ai".to_string())
    );
}
