//! Typed test; expectation pinned to the first `cases.jsonl` row.

use kiro_to_claude_response::kiro_to_claude_response;
use serde_json::json;

#[test]
fn missing_entropy_now_errors() {
    // Corpus row 1: kiroToClaudeResponse(0, true) ->
    // "Cannot read properties of undefined (reading 'now')"
    let err = kiro_to_claude_response(&json!(0), &json!(true), &json!({"$undefined": true})).unwrap_err();
    assert!(err.contains("now"), "err={err}");
}
