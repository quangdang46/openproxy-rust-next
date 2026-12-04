//! Typed unit tests for the Qoder executor helpers
//! (`open-sse/executors/qoder.js`).

use executors_qoder::{
    extract_text, is_billing_block, last_user_text, normalize_content, normalize_messages,
    stable_chat_record_id, stable_hash, truncate,
};
use serde_json::json;

#[test]
fn normalize_messages_non_array() {
    let out = normalize_messages(&json!("x")).unwrap();
    assert_eq!(out, json!({"messages": [], "systemText": ""}));
}

#[test]
fn normalize_content_string_passthrough() {
    assert_eq!(normalize_content(&json!("x")).unwrap(), "x");
    assert_eq!(normalize_content(&json!(null)).unwrap(), "");
    // Objects stringify via JS String() → "[object Object]".
    assert_eq!(
        normalize_content(&json!({"a": {"b": "c"}})).unwrap(),
        "[object Object]"
    );
}

#[test]
fn extract_text_from_content() {
    assert_eq!(extract_text(&json!("x")).unwrap(), "x");
    assert_eq!(extract_text(&json!({"a": "b"})).unwrap(), "[object Object]");
}

#[test]
fn last_user_text_empty_for_non_messages() {
    assert_eq!(last_user_text(&json!({"a": "b"})).unwrap(), "");
}

#[test]
fn stable_hash_deterministic() {
    // Recorded: stableHash("x") === "2d711642b726b044".
    assert_eq!(stable_hash(&json!("x"), Some(&[])).unwrap(), "2d711642b726b044");
    // Variadic parts change the digest.
    let a = stable_hash(&json!("x"), Some(&[json!(true)])).unwrap();
    let b = stable_hash(&json!("x"), Some(&[json!(false)])).unwrap();
    assert_ne!(a, b);
}

#[test]
fn stable_chat_record_id_shape() {
    let id = stable_chat_record_id(
        &json!({"a": "b"}),
        &json!(["a", 1]),
        &json!([]),
        &json!({"a": {"b": "c"}}),
    )
    .unwrap();
    assert_eq!(id.len(), 16, "record id is 16 hex chars: {id}");
}

#[test]
fn truncate_within_limit_returns_input() {
    // Recorded: truncate("x", {}) === "x" (NaN n → no truncation).
    assert_eq!(truncate(&json!("x"), &json!({})).unwrap(), json!("x"));
    // Falsy s → "".
    assert_eq!(truncate(&json!(0), &json!(null)).unwrap(), json!(""));
}

#[test]
fn is_billing_block_detection() {
    assert!(!is_billing_block(&json!(["a", 1])).unwrap());
    assert!(!is_billing_block(&json!({"a": {"b": "c"}})).unwrap());
    // String payloads are inspected; non-strings are never billing blocks.
    assert!(!is_billing_block(&json!(null)).unwrap());
}
