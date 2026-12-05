//! Typed unit tests for the `deepseekwebtools-rs` API.

use serde_json::json;
use webtools_rs::Entropy;

use deepseekwebtools_rs::{
    DeepSeekStage, build_tool_conversation_prompt, parse_deep_seek_tool_calls,
    serialize_deep_seek_tool_prompt,
};

fn tools() -> serde_json::Value {
    json!([
        {"type": "function", "function": {"name": "get_weather", "description": "Get weather", "parameters": {"type": "object"}}}
    ])
}

#[test]
fn serialize_prompt_empty_without_nonce_or_tools() {
    assert_eq!(
        serialize_deep_seek_tool_prompt(&tools(), None).unwrap(),
        ""
    );
    assert_eq!(
        serialize_deep_seek_tool_prompt(&json!([]), Some(&Entropy::new(Some("n".into()), None)))
            .unwrap(),
        ""
    );
}

#[test]
fn serialize_prompt_contains_nonce_and_schema() {
    let out = serialize_deep_seek_tool_prompt(
        &tools(),
        Some(&Entropy::new(Some("sekret".into()), None)),
    )
    .unwrap();
    assert!(out.contains("sekret"));
    assert!(out.contains("get_weather"));
    assert!(out.contains("Get weather"));
}

#[test]
fn conversation_prompt_folds_roles() {
    let messages = json!([
        {"role": "system", "content": "be nice"},
        {"role": "user", "content": "hi"},
        {"role": "assistant", "content": "hello"}
    ]);
    let out = build_tool_conversation_prompt(&messages, &json!("TOOLSYS")).unwrap();
    assert!(out.contains("TOOLSYS"));
    assert!(out.contains("be nice"));
    assert!(out.contains("User: hi"));
    assert!(out.contains("Assistant: hello"));
    // Falsy tool system prompt contributes nothing.
    let out2 = build_tool_conversation_prompt(&messages, &json!("")).unwrap();
    assert!(!out2.contains("TOOLSYS"));
}

#[test]
fn parse_plain_text_is_stage_parsed() {
    // String input always reaches the staged parser: no tool tags defers to
    // the canonical webTools parser → stage "parsed", toolCalls null.
    // Stage "none" is reserved for non-string/empty input.
    let out = parse_deep_seek_tool_calls("just an answer", None, &tools(), None, None).unwrap();
    assert_eq!(out.stage, DeepSeekStage::Parsed);
    assert_eq!(out.content, json!("just an answer"));
    assert!(out.tool_calls.is_null());
    assert_eq!(out.raw_text.as_deref(), Some("just an answer"));
}

#[test]
fn parse_fork_dsml_passthrough() {
    // forkDsml recognized + claims → stage "parsed" echoes fork content/calls.
    let fork = json!({"content": "FC", "toolCalls": [{"id": "x"}], "recognized": true});
    let out = parse_deep_seek_tool_calls("plain", None, &tools(), None, Some(&fork)).unwrap();
    assert_eq!(out.stage, DeepSeekStage::Parsed);
    assert_eq!(out.content, json!("FC"));
    assert_eq!(out.tool_calls, json!([{"id": "x"}]));
    assert_eq!(out.recognized, Some(json!(true)));
    assert!(out.raw_text.is_some());
}

#[test]
fn parse_non_object_fork_dsml_is_not_recognized() {
    let fork = json!("garbage");
    let out = parse_deep_seek_tool_calls("plain", None, &tools(), None, Some(&fork)).unwrap();
    // "garbage" fork has no recognized flag → normal path → canonical parse.
    assert_eq!(out.stage, DeepSeekStage::Parsed);
    assert_eq!(out.content, json!("plain"));
}
