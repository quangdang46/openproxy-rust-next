//! Typed test; expectation pinned to the first `cases.jsonl` row.

use claude_to_openai_response::claude_to_open_ai_response;
use serde_json::json;

#[test]
fn array_chunk_numeric_state_passthrough() {
    // Corpus row 1: claudeToOpenAIResponse(["a",1], 0, [])
    let out = claude_to_open_ai_response(&json!(["a", 1]), &json!(0), &json!([])).unwrap();
    assert_eq!(out["response"], serde_json::Value::Null);
    assert_eq!(out["state"], json!(0));
}
