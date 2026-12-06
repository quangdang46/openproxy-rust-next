//! Typed smoke tests for the real Ollama translator API. Expectations
//! are pinned to rows of the recorded `cases.jsonl` corpus.

use ollama_to_openai::{ollama_body_to_open_ai, ollama_to_open_ai_response};
use serde_json::json;

#[test]
fn staged_response_passthrough_identity() {
    // Corpus row: (0, 0, entropy) -> {response: null, state: 0}
    let out = ollama_to_open_ai_response(&json!(0), &json!(0), &json!({"a": {"b": "c"}})).unwrap();
    assert_eq!(out, json!({"response": null, "state": 0}));
}

#[test]
fn body_true_yields_default_completion_skeleton() {
    // Corpus row: (true, entropy) -> skeleton completion with NaN created.
    let out = ollama_body_to_open_ai(&json!(true), &json!({"a": {"b": "c"}})).unwrap();
    assert_eq!(out["id"], json!("chatcmpl-undefined"));
    assert_eq!(out["object"], json!("chat.completion"));
    assert_eq!(out["model"], json!("ollama"));
    assert_eq!(out["choices"][0]["finish_reason"], json!("stop"));
    assert_eq!(out["usage"], serde_json::Value::Null);
}
