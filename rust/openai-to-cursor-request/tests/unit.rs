//! Typed unit tests for the OpenAI → Cursor
//! request translator (`open-sse/translator/request/openai-to-cursor.js`).

use openai_to_cursor_request::openai_to_cursor_request;
use serde_json::json;

#[test]
fn minimal_request_defaults() {
    // Recorded: ({}, 0, {"a":"b"}, null) -> {"messages":[],"max_tokens":32000}.
    let out = openai_to_cursor_request(
        &json!({}),
        &json!(0),
        &json!({"a": "b"}),
        &json!(null),
    )
    .unwrap();
    assert_eq!(out, json!({"messages": [], "max_tokens": 32000}));
}
