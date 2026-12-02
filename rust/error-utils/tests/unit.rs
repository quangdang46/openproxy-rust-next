//! Typed unit tests for `build_error_body`.

use error_rs::build_error_body;
use serde_json::{Value, json};

#[test]
fn table_lookups() {
    let b = build_error_body(&json!(404), &json!("nope"));
    assert_eq!(b.error_type, "invalid_request_error");
    assert_eq!(b.code, "model_not_found");
    assert_eq!(b.message, json!("nope"));

    let b = build_error_body(&json!(429), &Value::Null);
    assert_eq!(b.error_type, "rate_limit_error");
    assert_eq!(b.code, "rate_limit_exceeded");
    // Falsy message → DEFAULT_ERROR_MESSAGES.
    assert_eq!(b.message, json!("Rate limit exceeded"));

    let b = build_error_body(&json!(500), &json!(""));
    assert_eq!(b.error_type, "server_error");
    assert_eq!(b.code, "internal_server_error");
    assert_eq!(b.message, json!("Internal server error"));
}

#[test]
fn key_coercion() {
    // String/number/float/array keys all hit the same table row.
    for key in [json!("404"), json!(404.0), json!([404]), json!(" 404 ")] {
        // " 404 " does NOT trim — ToPropertyKey is not ToNumber.
        let expected_code = if key == json!(" 404 ") { "" } else { "model_not_found" };
        let b = build_error_body(&key, &Value::Null);
        assert_eq!(b.code, expected_code, "key={key}");
    }
    // Bool/null/object keys miss the table → invalid_request_error.
    for key in [json!(true), Value::Null, json!({}), json!(["x"])] {
        let b = build_error_body(&key, &Value::Null);
        assert_eq!(b.error_type, "invalid_request_error", "key={key}");
        assert_eq!(b.code, "");
    }
}

#[test]
fn server_error_fallback() {
    // Non-table numeric-ish keys ≥500 → server_error.
    for key in [json!(599), json!("599"), json!("0x1F4"), json!([599])] {
        let b = build_error_body(&key, &Value::Null);
        assert_eq!(b.error_type, "server_error", "key={key}");
        assert_eq!(b.code, "internal_server_error");
        assert_eq!(b.message, json!("An error occurred"));
    }
    // Non-numeric keys <500 or NaN → invalid_request_error.
    for key in [json!("abc"), json!(""), json!([])] {
        let b = build_error_body(&key, &Value::Null);
        assert_eq!(b.error_type, "invalid_request_error", "key={key}");
    }
}

#[test]
fn message_passthrough_and_fallback() {
    // Truthy non-string messages pass through verbatim.
    for msg in [json!(5), json!({"detail": "x"}), json!([1]), json!("0")] {
        let b = build_error_body(&json!(400), &msg);
        assert_eq!(b.message, msg, "msg={msg}");
    }
    // Falsy → default message for the key.
    let b = build_error_body(&json!(401), &json!(false));
    assert_eq!(b.message, json!("Invalid API key provided"));
    // Unknown key + falsy → "An error occurred".
    let b = build_error_body(&json!("xyz"), &Value::Null);
    assert_eq!(b.message, json!("An error occurred"));
}

#[test]
fn to_value_shape() {
    let b = build_error_body(&json!(429), &json!("slow down"));
    assert_eq!(
        b.to_value(),
        json!({"error": {"message": "slow down", "type": "rate_limit_error", "code": "rate_limit_exceeded"}})
    );
}
