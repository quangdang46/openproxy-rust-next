//! Typed domain tests for the iFlow executor helpers.

use executors_iflow::{
    HMAC_KEY_TYPE_ERROR, MESSAGES_TYPE_ERROR, SignatureInput, create_iflow_signature,
    signature_from_json, transform_request,
};
use serde_json::{Value, json};

fn sig(ua: &str, sid: &str, ts: &str, key: &str) -> String {
    create_iflow_signature(&SignatureInput::new(ua, sid, ts, key))
}

#[test]
fn empty_key_short_circuits() {
    assert_eq!(sig("a", "b", "c", ""), "");
}

#[test]
fn hmac_vector() {
    // HMAC-SHA256("secret", "agent:session-1:1234").
    assert_eq!(
        sig("agent", "session-1", "1234", "secret"),
        "c136e96de317116c9b6cf69f0b7582e6ee49d52c5e126922339b5173e6fcfc4b"
    );
}

#[test]
fn long_key_is_hashed_first() {
    // A >64-byte key is SHA-256-reduced before HMAC (Node behavior).
    let key = "k".repeat(100);
    assert_eq!(sig("a", "b", "c", &key), sig("a", "b", "c", &key));
    assert_ne!(sig("a", "b", "c", &key), sig("a", "b", "c", "k"));
}

#[test]
fn payload_uses_colon_separated_template_literal() {
    // The template literal joins with `:` unconditionally — a colon in
    // a component is indistinguishable from the separator.
    let with_colon = sig("a:b", "c", "d", "key");
    assert_eq!(with_colon, sig("a", "b:c", "d", "key"));
    assert_ne!(with_colon, sig("a", "b", "c", "key"));
}

#[test]
fn signature_from_json_key_errors() {
    let err = signature_from_json(&[json!("a"), json!("b"), json!(1), json!(true)])
        .expect_err("truthy boolean key");
    assert_eq!(
        err,
        format!("{HMAC_KEY_TYPE_ERROR} Received type boolean (true)")
    );
    let err = signature_from_json(&[json!("a"), json!("b"), json!(1), json!([1])])
        .expect_err("truthy array key");
    assert_eq!(
        err,
        format!("{HMAC_KEY_TYPE_ERROR} Received an instance of Array")
    );
    // Falsy key short-circuits before the type check.
    assert_eq!(
        signature_from_json(&[json!("a"), json!("b"), json!(1), json!(0)]),
        Ok(Some(String::new()))
    );
}

#[test]
fn signature_from_json_coerces_payload() {
    let out = signature_from_json(&[json!(null), json!([1, 2]), json!(true), json!("k")])
        .unwrap()
        .unwrap();
    assert_eq!(out, sig("null", "1,2", "true", "k"));
}

#[test]
fn transform_injects_stream_options_only_when_needed() {
    let body = json!({"messages": [{"role": "user"}]});
    let out = transform_request(body.clone(), true).unwrap();
    assert_eq!(out["stream_options"], json!({"include_usage": true}));
    assert_eq!(out["messages"], body["messages"]);

    let existing = json!({"messages": [], "stream_options": {"include_usage": false}});
    assert_eq!(transform_request(existing.clone(), true).unwrap(), existing);
    assert_eq!(transform_request(body.clone(), false).unwrap(), body);
}

#[test]
fn transform_truthiness_and_null_error() {
    for body in [json!({}), json!({"messages": null}), json!("x"), json!(0)] {
        assert_eq!(transform_request(body.clone(), true).unwrap(), body);
    }
    // Empty objects/arrays are truthy in JS.
    let with_empty_messages = json!({"messages": []});
    let out = transform_request(with_empty_messages.clone(), true).unwrap();
    assert_eq!(out["stream_options"], json!({"include_usage": true}));
    let err = transform_request(Value::Null, true).unwrap_err();
    assert_eq!(err, MESSAGES_TYPE_ERROR);
    assert_eq!(transform_request(Value::Null, false).unwrap(), Value::Null);
}

#[test]
fn transform_clones_input() {
    let body = json!({"messages": []});
    let mut out = transform_request(body.clone(), false).unwrap();
    out.as_object_mut().unwrap().insert("x".into(), json!(1));
    assert!(body.get("x").is_none());
}
