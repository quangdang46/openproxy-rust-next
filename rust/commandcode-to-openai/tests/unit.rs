//! Typed test; expectation pinned to the first `cases.jsonl` row.

use commandcode_to_openai::command_code_to_open_ai_response;
use serde_json::json;

#[test]
fn numeric_chunk_array_state_passthrough() {
    // Corpus row 1: commandCodeToOpenAIResponse(0, [], {a:{b:c}})
    let out = command_code_to_open_ai_response(&json!(0), &json!([]), &json!({"a": {"b": "c"}})).unwrap();
    assert_eq!(out["response"], serde_json::Value::Null);
    assert_eq!(out["state"], json!([]));
}
