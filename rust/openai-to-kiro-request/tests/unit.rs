//! Typed unit tests for the OpenAI → Kiro
//! request translator (`open-sse/translator/request/openai-to-kiro.js`).

use openai_to_kiro_request::openai_to_kiro_request;
use serde_json::json;

#[test]
fn minimal_request_shape() {
    // Recorded ok:
    // ("m", {"messages":[{"role":"user","content":"hi"}]}, true,
    //  {"rawHeaders":{"x-session-id":"sess-168"},"connectionId":"conn-168",
    //   "providerSpecificData":{"authMethod":"api_key"}},
    //  {"now":1767225600000_i64,"uuid":"123e4567-e89b-42d3-a456-426614174000"})
    let out = openai_to_kiro_request(
        &json!("m"),
        &json!({"messages": [{"role": "user", "content": "hi"}]}),
        &json!(true),
        &json!({
            "rawHeaders": {"x-session-id": "sess-168"},
            "connectionId": "conn-168",
            "providerSpecificData": {"authMethod": "api_key"},
        }),
        &json!({"now": 1767225600000_i64, "uuid": "123e4567-e89b-42d3-a456-426614174000"}),
    )
    .unwrap();
    assert_eq!(out["__kiroUpstreamModel"], json!("m"));
    assert_eq!(out["inferenceConfig"]["maxTokens"], json!(32000));
    let content = out["conversationState"]["currentMessage"]["userInputMessage"]["content"]
        .as_str()
        .unwrap();
    assert!(content.contains("hi"), "user text carried through: {content}");
    assert!(
        content.contains("2026-01-01"),
        "entropy.now pins the clock: {content}"
    );
}

#[test]
fn null_body_throws_messages_read() {
    // Recorded: body null -> "Cannot read properties of null
    // (reading 'messages')".
    let out = openai_to_kiro_request(
        &json!("m"),
        &json!(null),
        &json!(true),
        &json!({}),
        &json!({"now": 0}),
    );
    assert!(out.is_err());
}
