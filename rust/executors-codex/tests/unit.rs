//! Typed smoke tests for the real Codex executor helpers.

use executors_codex::{extract_sse_error_message, find_nested_message, is_codex_responses_lite_model};
use serde_json::Value;
use serde_json::json;

#[test]
fn lite_model_detection() {
    // The recorded id set is exact-match, not a substring rule.
    assert!(!is_codex_responses_lite_model("gpt-5.1-codex-lite"));
    assert!(!is_codex_responses_lite_model("gpt-5"));
}

#[test]
fn nested_message_and_sse_error() {
    let value = json!({"message": "nested error"});
    assert_eq!(find_nested_message(&value, None).unwrap(), Some("nested error".into()));
    let sse = "data: {\"error\": {\"message\": \"bad\"}}\n";
    assert_eq!(extract_sse_error_message(sse, &Value::Null).unwrap(), Some("bad".into()));
}
