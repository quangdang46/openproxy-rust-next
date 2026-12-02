//! Typed unit tests for the db column helpers.

use helpers_rs::{parse_json, strip_null_bytes, stringify_json};
use serde_json::{Value, json};

#[test]
fn parse_json_nullish_and_passthrough() {
    // null str → fallback (or null).
    assert_eq!(parse_json(&Value::Null, None), Value::Null);
    assert_eq!(parse_json(&Value::Null, Some(&json!({"d": 1}))), json!({"d": 1}));
    // Non-string str passes through untouched.
    for v in [json!(0), json!(true), json!({"a": "b"}), json!([1, 2])] {
        assert_eq!(parse_json(&v, Some(&json!("fb"))), v);
    }
}

#[test]
fn parse_json_strings() {
    assert_eq!(parse_json(&json!("{\"a\":1}"), None), json!({"a": 1}));
    assert_eq!(parse_json(&json!("[1,2]"), None), json!([1, 2]));
    assert_eq!(parse_json(&json!("\"hi\""), None), json!("hi"));
    assert_eq!(parse_json(&json!("null"), None), Value::Null);
    // Parse failure → fallback (or null).
    assert_eq!(parse_json(&json!("x"), Some(&json!(true))), json!(true));
    assert_eq!(parse_json(&json!("x"), None), Value::Null);
    assert_eq!(parse_json(&json!(""), None), Value::Null);
    assert_eq!(parse_json(&json!("  "), None), Value::Null);
    // f64-overflow literal: JS yields Infinity (unrepresentable) → the
    // typed API takes the failure path (documented divergence).
    assert_eq!(parse_json(&json!("1e999"), Some(&json!("fb"))), json!("fb"));
}

#[test]
fn stringify_json_basics() {
    assert_eq!(stringify_json(&json!(null)), "null");
    assert_eq!(stringify_json(&json!(true)), "true");
    assert_eq!(stringify_json(&json!("x")), "\"x\"");
    assert_eq!(stringify_json(&json!({"a": "b"})), "{\"a\":\"b\"}");
    assert_eq!(stringify_json(&json!([1, "a", null])), "[1,\"a\",null]");
    assert_eq!(stringify_json(&json!({})), "{}");
    assert_eq!(stringify_json(&json!([])), "[]");
}

#[test]
fn stringify_json_js_number_format() {
    // V8 Number::toString rules — the reason js-bridge is a dependency.
    let v = json!({"n": 9007199254740992u64, "f": 1e21, "t": 0.1, "neg": -7});
    assert_eq!(
        stringify_json(&v),
        "{\"n\":9007199254740992,\"f\":1e+21,\"t\":0.1,\"neg\":-7}"
    );
    assert_eq!(stringify_json(&json!(1e-7)), "1e-7");
    assert_eq!(stringify_json(&json!(0.000001)), "0.000001");
    assert_eq!(stringify_json(&json!(-0.0)), "0");
}

#[test]
fn strip_null_bytes_strings_only() {
    assert_eq!(
        strip_null_bytes(&json!("a\0b\0c")),
        json!("abc")
    );
    assert_eq!(strip_null_bytes(&json!("\0\0")), json!(""));
    assert_eq!(strip_null_bytes(&json!("clean")), json!("clean"));
    // Non-strings pass through; no recursion into objects/arrays.
    for v in [
        json!(0),
        json!(null),
        json!(true),
        json!({"a": "x\0y"}),
        json!(["x\0y"]),
        json!([]),
    ] {
        assert_eq!(strip_null_bytes(&v), v);
    }
}
