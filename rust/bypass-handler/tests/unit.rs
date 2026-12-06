//! Expectations from `bypassHandler.js:11-102,219,277`.

use bypass_handler::{get_text, merge_chunks_to_response, naming_title, openai_response, openai_streaming_chunks, should_bypass};
use serde_json::json;

#[test]
fn get_text_shapes() {
    assert_eq!(get_text(Some(&json!("hi"))), "hi");
    assert_eq!(get_text(Some(&json!([{"type": "text", "text": "a"}, {"type": "image"}, {"type": "text", "text": "b"}]))), "a b");
    assert_eq!(get_text(Some(&json!(42))), "");
    assert_eq!(get_text(None), "");
}

#[test]
fn bypass_patterns() {
    let ua = "claude-cli/1.0";
    let title = json!({"messages": [{"role": "assistant", "content": [{"text": "{"}]}]});
    assert_eq!(should_bypass(&title, ua, false, &[]), Some(false));
    let warm = json!({"messages": [{"role": "user", "content": "Warmup"}]});
    assert_eq!(should_bypass(&warm, ua, false, &[]), Some(false));
    let count = json!({"messages": [{"role": "user", "content": "count"}]});
    assert_eq!(should_bypass(&count, ua, false, &[]), Some(false));
    let hello = json!({"messages": [{"role": "user", "content": "hello there"}]});
    assert_eq!(should_bypass(&hello, ua, false, &["hello".into()]), Some(false));
    assert_eq!(should_bypass(&hello, ua, false, &[]), None);
    assert_eq!(should_bypass(&hello, "curl/8", false, &["hello".into()]), None);
    let naming = json!({"system": "you are isNewTopic naming", "messages": [{"role": "user", "content": "Fix the login bug please now"}]});
    assert_eq!(should_bypass(&naming, ua, true, &[]), Some(true));
    assert_eq!(naming_title(&naming), "Fix the login");
}

#[test]
fn openai_payloads() {
    let resp = openai_response("m1", "hello", "chatcmpl-1", 1700000000);
    assert_eq!(resp["object"], json!("chat.completion"));
    assert_eq!(resp["usage"]["total_tokens"], json!(2));
    let chunks = openai_streaming_chunks(&resp);
    let arr = chunks.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["choices"][0]["delta"]["content"], json!("hello"));
    assert_eq!(arr[1]["choices"][0]["finish_reason"], json!("stop"));
    assert_eq!(arr[1]["usage"], resp["usage"]);
}

#[test]
fn merge_claude_usage() {
    let chunks = vec![
        json!({"type": "message_start", "message": {"id": "msg_1", "usage": {"input_tokens": 10, "cache_read_input_tokens": 3}}}),
        json!({"type": "message_delta", "usage": {"output_tokens": 7, "input_tokens": 99}}),
    ];
    let out = merge_chunks_to_response(&chunks, true, &json!({}));
    assert_eq!(out["id"], json!("msg_1"));
    assert_eq!(out["usage"]["input_tokens"], json!(10));
    assert_eq!(out["usage"]["cache_read_input_tokens"], json!(3));
    assert_eq!(out["usage"]["output_tokens"], json!(7));
    let plain = merge_chunks_to_response(&chunks, false, &json!({}));
    assert_eq!(plain["type"], json!("message_delta"));
    assert_eq!(merge_chunks_to_response(&[], false, &json!({"x": 1})), json!({"x": 1}));
}
