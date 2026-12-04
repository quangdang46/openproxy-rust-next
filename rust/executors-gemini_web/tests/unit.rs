//! Typed unit tests for `build_gemini_prompt` /
//! `build_gemini_tool_prompt` (`open-sse/executors/gemini-web.js`).

use executors_gemini_web::{build_gemini_prompt, build_gemini_tool_prompt};
use serde_json::json;

#[test]
fn empty_messages_yields_empty_prompt() {
    assert_eq!(build_gemini_prompt(&json!([])).unwrap(), "");
    assert_eq!(build_gemini_tool_prompt(&json!([])).unwrap(), "");
}

#[test]
fn non_array_messages_is_an_error() {
    assert!(build_gemini_prompt(&json!(null)).is_err());
    assert!(build_gemini_prompt(&json!("x")).is_err());
    assert!(build_gemini_tool_prompt(&json!(42)).is_err());
}

#[test]
fn user_and_assistant_text_is_joined() {
    // Recorded corpus: text parts concatenate into the prompt.
    let out = build_gemini_prompt(&json!([
        {"role": "user", "content": "hello"},
    ]))
    .unwrap();
    assert!(out.contains("hello"), "prompt should contain user text: {out:?}");
}

#[test]
fn system_messages_feed_tool_prompt() {
    let out = build_gemini_tool_prompt(&json!([
        {"role": "system", "content": "sys rules"},
        {"role": "user", "content": "hi"},
    ]))
    .unwrap();
    assert!(out.contains("sys rules"), "tool prompt keeps system text: {out:?}");
}
