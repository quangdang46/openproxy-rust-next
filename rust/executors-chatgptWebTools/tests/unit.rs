//! Expectations from `chatgptWebTools.js:17,23,32,54`.

use executors_chatgptWebTools::{apply_tool_calls_to_json, sse_chunk, tool_completion_sse_chunks};
use serde_json::json;

#[test]
fn sse_framing() {
    assert_eq!(sse_chunk(&json!({"a": 1})), "data: {\"a\":1}\n\n");
}

#[test]
fn tool_completion_replay_shape() {
    let completion = json!({"choices": [{"message": {"tool_calls": [{"id": "c1", "type": "function", "function": {"name": "f", "arguments": "{}"}}]}, "finish_reason": "tool_calls"}]});
    let chunks = tool_completion_sse_chunks(&completion, "chatcmpl-9", &json!(1700000000), "gpt-5");
    assert_eq!(chunks.len(), 4);
    assert!(chunks[0].contains("\"role\":\"assistant\""));
    assert!(chunks[1].contains("\"index\":0"));
    assert!(chunks[1].contains("\"id\":\"c1\""));
    assert!(chunks[2].contains("\"finish_reason\":\"tool_calls\""));
    assert_eq!(chunks[3], "data: [DONE]\n\n");
}

#[test]
fn content_replay_uses_stop_default() {
    let completion = json!({"choices": [{"message": {"content": "hi"}}]});
    let chunks = tool_completion_sse_chunks(&completion, "id1", &json!(1), "m");
    assert_eq!(chunks.len(), 3);
    assert!(chunks[1].contains("\"content\":\"hi\""));
    assert!(chunks[1].contains("\"finish_reason\":\"stop\""));
}

#[test]
fn json_rewrite_paths() {
    let body = "{\"choices\":[{\"message\":{\"content\":\"<tool>x</tool>\"}}]}";
    let with_calls = apply_tool_calls_to_json(body, &json!({"content": "clean", "toolCalls": [{"id": "c1"}], "finishReason": "tool_calls"}));
    let parsed: serde_json::Value = serde_json::from_str(&with_calls).unwrap();
    assert_eq!(parsed["choices"][0]["message"]["tool_calls"], json!([{"id": "c1"}]));
    assert_eq!(parsed["choices"][0]["message"]["content"], json!(null));
    assert_eq!(parsed["choices"][0]["finish_reason"], json!("tool_calls"));
    let cleaned = apply_tool_calls_to_json(body, &json!({"content": "clean", "toolCalls": null}));
    let parsed2: serde_json::Value = serde_json::from_str(&cleaned).unwrap();
    assert_eq!(parsed2["choices"][0]["message"]["content"], json!("clean"));
    assert_eq!(apply_tool_calls_to_json("not json", &json!({})), "not json");
}
