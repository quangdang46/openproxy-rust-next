//! Typed test; expectation pinned to the first `cases.jsonl` row.

use claude_to_kiro_request::claude_to_kiro_request;
use serde_json::json;

#[test]
fn null_body_errors_on_messages() {
    // Corpus row 1: claudeToKiroRequest("claude-sonnet-4.5", null, true, creds, {now})
    // -> "Cannot read properties of null (reading 'messages')"
    let err = claude_to_kiro_request(
        &json!("claude-sonnet-4.5"),
        &json!(null),
        &json!(true),
        &json!({"rawHeaders": {"x-session-id": "sid-1"}, "providerSpecificData": {}, "connectionId": "conn-sid-1"}),
        &json!({"now": 1767225600000i64}),
    ).unwrap_err();
    assert!(err.contains("messages"), "err={err}");
}
