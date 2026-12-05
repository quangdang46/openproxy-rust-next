//! Domain unit tests for `filter_to_open_ai_format`.

use openai_format::filter_to_open_ai_format;
use serde_json::{Value, json};

fn run(body: Value, opts: Option<Value>) -> (Value, Result<(), String>) {
    let mut b = body;
    let r = filter_to_open_ai_format(&mut b, opts.as_ref());
    (b, r)
}

#[test]
fn early_return_without_messages_array() {
    for body in [json!({}), json!({"messages": null}), json!({"messages": "x"}), json!(null)] {
        let (b, r) = run(body.clone(), None);
        // null body throws (JS reads .messages on null); others return unchanged
        if body.is_null() {
            assert!(r.is_err());
        } else {
            assert!(r.is_ok());
            assert_eq!(b, body);
        }
    }
}

#[test]
fn developer_role_becomes_system() {
    let (b, r) = run(
        json!({"messages": [{"role": "developer", "content": "be nice"}]}),
        None,
    );
    assert!(r.is_ok());
    assert_eq!(b["messages"][0]["role"], json!("system"));
    assert_eq!(b["messages"][0]["content"], json!("be nice"));
}

#[test]
fn thinking_and_unknown_blocks_dropped() {
    let (b, r) = run(
        json!({"messages": [{"role": "user", "content": [
            {"type": "thinking", "thinking": "hmm"},
            {"type": "text", "text": "hello"},
            {"type": "redacted_thinking", "data": "x"},
            {"type": "tool_use", "id": "t1"},
            {"type": "image_url", "image_url": {"url": "u"}}
        ]}]}),
        None,
    );
    assert!(r.is_ok());
    let parts = b["messages"][0]["content"].as_array().unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0]["type"], json!("text"));
    assert_eq!(parts[1]["type"], json!("image_url"));
}

#[test]
fn signature_stripped_cache_control_kept_only_with_opt() {
    let mk = || {
        json!({"messages": [{"role": "user", "content": [
            {"type": "text", "text": "hi", "signature": "sig",
             "cache_control": {"type": "ephemeral"}}
        ]}]})
    };
    let (b1, _) = run(mk(), None);
    let p1 = &b1["messages"][0]["content"][0];
    assert!(p1.get("signature").is_none());
    assert!(p1.get("cache_control").is_none());

    let (b2, _) = run(mk(), Some(json!({"preserveCacheControl": true})));
    let p2 = &b2["messages"][0]["content"][0];
    assert!(p2.get("signature").is_none());
    assert_eq!(p2["cache_control"], json!({"type": "ephemeral"}));
    // cache_control re-appended LAST
    let keys: Vec<_> = p2.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys.last().unwrap(), "cache_control");
}

#[test]
fn all_blocks_dropped_becomes_empty_text() {
    let (b, r) = run(
        json!({"messages": [{"role": "user", "content": [
            {"type": "thinking", "thinking": "x"}
        ]}]}),
        None,
    );
    assert!(r.is_ok());
    // pass 1 substitutes [{type:"text",text:""}], then pass 2 drops the
    // now-empty message entirely.
    assert_eq!(b["messages"], json!([]));
}

#[test]
fn empty_text_messages_dropped_tool_and_toolcalls_kept() {
    let (b, r) = run(
        json!({"messages": [
            {"role": "user", "content": "   "},
            {"role": "assistant", "content": "", "tool_calls": [{"id": "c1"}]},
            {"role": "tool", "content": ""},
            {"role": "user", "content": "real"}
        ]}),
        None,
    );
    assert!(r.is_ok());
    let msgs = b["messages"].as_array().unwrap();
    assert_eq!(msgs.len(), 3);
    assert_eq!(msgs[0]["role"], json!("assistant"));
    assert_eq!(msgs[1]["role"], json!("tool"));
    assert_eq!(msgs[2]["content"], json!("real"));
}

#[test]
fn tools_flattened_and_empty_removed() {
    let (b, r) = run(
        json!({
            "messages": [{"role": "user", "content": "hi"}],
            "tools": [
                {"type": "function", "function": {"name": "f1"}},
                {"name": "g", "description": "does g", "input_schema": {"type": "object"}},
                {"functionDeclarations": [{"name": "h", "description": "d",
                    "parameters": {"type": "object", "properties": {}}}]}
            ],
            "tool_choice": {"type": "any"}
        }),
        None,
    );
    assert!(r.is_ok());
    let tools = b["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 3);
    assert_eq!(tools[1]["type"], json!("function"));
    assert_eq!(tools[1]["function"]["name"], json!("g"));
    assert_eq!(tools[1]["function"]["description"], json!("does g"));
    assert_eq!(tools[2]["function"]["name"], json!("h"));
    assert_eq!(b["tool_choice"], json!("required"));

    let (b2, _) = run(
        json!({"messages": [{"role": "user", "content": "hi"}], "tools": []}),
        None,
    );
    assert!(b2.get("tools").is_none());
}

#[test]
fn tool_choice_variants() {
    let (b, _) = run(
        json!({"messages": [{"role": "user", "content": "hi"}],
               "tool_choice": {"type": "tool", "name": "f"}}),
        None,
    );
    assert_eq!(
        b["tool_choice"],
        json!({"type": "function", "function": {"name": "f"}})
    );
}

#[test]
fn null_opts_throws_like_js() {
    let mut b = json!({"messages": [{"role": "user", "content": "hi"}]});
    let err = filter_to_open_ai_format(&mut b, Some(&Value::Null)).unwrap_err();
    assert!(err.contains("preserveCacheControl"), "{err}");
}
