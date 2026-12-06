//! Typed test; expectation pinned to the first `cases.jsonl` row.

use gemini_to_openai::gemini_to_open_ai_response;
use serde_json::json;

#[test]
fn string_chunk_array_state_passthrough() {
    // Corpus row 1: geminiToOpenAIResponse("x", [], {a:b})
    let out = gemini_to_open_ai_response(&json!("x"), &json!([]), &json!({"a": "b"})).unwrap();
    assert_eq!(out["response"], serde_json::Value::Null);
    assert_eq!(out["state"], json!([]));
}
