//! Typed test; expectation pinned to the first `cases.jsonl` row.

use claude_to_openai::claude_to_open_ai_request;
use serde_json::json;

#[test]
fn empty_object_skeleton() {
    // Corpus row 1: ({}, {a:{b:c}}, "x", 0, {a:b}) -> {model:{}, messages:[], stream:"x"}
    let out = claude_to_open_ai_request(&json!({}), &json!({"a": {"b": "c"}}), &json!("x"), &json!(0), &json!({"a": "b"})).unwrap();
    assert_eq!(out["model"], json!({}));
    assert_eq!(out["messages"], json!([]));
    assert_eq!(out["stream"], json!("x"));
}
