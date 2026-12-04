//! Typed unit tests for the OpenAI → Claude
//! response translator (`open-sse/translator/response/openai-to-claude.js`).

use openai_to_claude_response::openai_to_claude_response;
use serde_json::json;

#[test]
fn null_entropy_throws_on_now() {
    // Recorded: ({"a":{"b":"c"}}, null, null) -> "Cannot read
    // properties of null (reading 'now')".
    let out = openai_to_claude_response(
        &json!({"a": {"b": "c"}}),
        &json!(null),
        &json!(null),
    );
    assert!(out.is_err());
}

#[test]
fn does_not_panic_on_edge_inputs() {
    let u = openai_to_claude_response::js::undefined();
    // Smoke: falsy chunk + undefined entropy must return, not panic.
    let _ = openai_to_claude_response(&json!(null), &json!(null), &u);
    let _ = openai_to_claude_response(&json!(0), &json!("x"), &u);
}
