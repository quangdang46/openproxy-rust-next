//! Typed unit tests for the OpenAI → Claude
//! request translator (`open-sse/translator/request/openai-to-claude.js`).

use openai_to_claude_request::{
    openai_to_claude_request, openai_to_claude_request_for_antigravity,
};
use serde_json::json;

fn undef() -> serde_json::Value {
    openai_to_claude_request::js::undefined()
}

#[test]
fn minimal_request_gets_claude_code_system() {
    // Recorded: ([], {}, ["a",1]) + undefined env ->
    // {"model":[],"max_tokens":64000,"stream":["a",1],"messages":[],
    //  "system":[{"type":"text","text":"You are Claude Code, ..."}]}.
    let u = undef();
    let out = openai_to_claude_request(&json!([]), &json!({}), &json!(["a", 1]), &u).unwrap();
    assert_eq!(out["model"], json!([]));
    assert_eq!(out["max_tokens"], json!(64000));
    assert_eq!(out["stream"], json!(["a", 1]));
    assert_eq!(out["messages"], json!([]));
    assert_eq!(
        out["system"][0]["type"],
        json!("text"),
        "default Claude Code system prompt is injected"
    );
}

#[test]
fn null_body_throws_for_antigravity_variant() {
    // Recorded: ("x", null, null) -> "Cannot read properties of null
    // (reading 'max_tokens')".
    let out = openai_to_claude_request_for_antigravity(
        &json!("x"),
        &json!(null),
        &json!(null),
        &json!(null),
    );
    assert!(out.is_err());
}
