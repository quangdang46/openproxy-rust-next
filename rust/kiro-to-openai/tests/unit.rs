//! Typed smoke tests for the real Kiro translator API. Expectations
//! are pinned to rows of the recorded `cases.jsonl` corpus.

use kiro_to_openai::kiro_to_open_ai_response;
use serde_json::json;

#[test]
fn null_chunk_keeps_string_state() {
    // Corpus row: (null, "x", entropy) -> {response: null, state: "x"}
    let out = kiro_to_open_ai_response(&json!(null), &json!("x"), &json!({"a": "b"})).unwrap();
    assert_eq!(out, json!({"response": null, "state": "x"}));
}

#[test]
fn empty_object_chunk_inits_state_fields() {
    // Corpus row: ({}, {a:{b:c}}, []) -> state gains responseId/created/chunkIndex.
    let out = kiro_to_open_ai_response(&json!({}), &json!({"a": {"b": "c"}}), &json!([])).unwrap();
    assert_eq!(out["response"], serde_json::Value::Null);
    assert_eq!(out["state"]["responseId"], json!("chatcmpl-undefined"));
    assert_eq!(out["state"]["chunkIndex"], json!(0));
    assert_eq!(out["state"]["a"], json!({"b": "c"}));
}
