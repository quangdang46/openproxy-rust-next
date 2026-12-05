//! Hand-written tests for `parse_chat_gpt_web_direct_conversation`.
//! The recorded corpus only exercises the non-string/empty guard;
//! these cover the string-input paths.

use chatgpt_web_browser_session::{parse_chat_gpt_web_direct_conversation, port};
use serde_json::Value;

#[test]
fn empty_and_whitespace_inputs() {
    for s in ["", "   ", "\n\t ", "\u{00a0}"] {
        let err = parse_chat_gpt_web_direct_conversation(s).unwrap_err();
        assert_eq!(
            err, "ChatGPT Web direct conversation returned an empty stream",
            "input {s:?}"
        );
    }
}

#[test]
fn nonempty_garbage_is_incomplete_document() {
    // Non-empty string that is not a valid assistant document -> the
    // recorded `terminalResult`/`maybeTerminalResult` error path.
    let err = parse_chat_gpt_web_direct_conversation("hello world").unwrap_err();
    assert!(
        err.starts_with("ChatGPT Web assistant document is incomplete"),
        "unexpected error: {err}"
    );
}

#[test]
fn port_accepts_wire_values() {
    // The wire-Value form preserves the JS non-string TypeError path.
    let err = port::parse_chat_gpt_web_direct_conversation(Value::Null).unwrap_err();
    assert_eq!(err, "ChatGPT Web direct conversation returned an empty stream");
    let err = port::parse_chat_gpt_web_direct_conversation(Value::Bool(true)).unwrap_err();
    assert_eq!(err, "ChatGPT Web direct conversation returned an empty stream");
    // A real string flows through identically.
    let err = port::parse_chat_gpt_web_direct_conversation(Value::String("x".into()))
        .unwrap_err();
    assert!(err.starts_with("ChatGPT Web assistant document is incomplete"));
}
