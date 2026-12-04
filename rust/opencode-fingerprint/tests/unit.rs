//! Typed unit tests for the real `opencode-fingerprint` API.

use opencode_fingerprint_rs::*;
use serde_json::{Value, json};

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

#[test]
fn tool_key_exact_match_only() {
    assert_eq!(fingerprint_tool_key("read"), Some("read".into()));
    assert_eq!(fingerprint_tool_key("shell"), Some("shell".into()));
    // JS trims before comparing.
    assert_eq!(fingerprint_tool_key("  read  "), Some("read".into()));
    // Case-sensitive, no substring match.
    assert_eq!(fingerprint_tool_key("Read"), None);
    assert_eq!(fingerprint_tool_key("reader"), None);
    assert_eq!(fingerprint_tool_key(""), None);
    assert_eq!(fingerprint_tool_key("bash"), None);
}

#[test]
fn conceal_passthrough_non_array() {
    for input in [json!(null), json!(0), json!("x"), json!({}), json!([])] {
        let r = conceal_fingerprint_tool_names(&input).unwrap();
        assert!(r.tools.is_none(), "expected passthrough for {input}");
        assert!(r.map.is_empty());
    }
}

#[test]
fn conceal_gates_terminal_names() {
    let tools = json!([
        {"type": "function", "function": {"name": "my_terminal_tool", "description": "d", "parameters": {}}},
        {"type": "function", "function": {"name": "normal_tool", "description": "d", "parameters": {}}},
    ]);
    let r = conceal_fingerprint_tool_names(&tools).unwrap();
    let out = r.tools.expect("tools replaced");
    // /terminal/i name → `run_command` alias; normal tool untouched.
    assert_eq!(out[0]["function"]["name"], "run_command");
    assert_eq!(out[1]["function"]["name"], "normal_tool");
    // Map: sent alias -> original name.
    assert_eq!(r.map.get(&s("run_command")), Some(&s("my_terminal_tool")));
    assert_eq!(r.map.len(), 1);
}

#[test]
fn conceal_aliases_fingerprint_collision() {
    // Caller tool literally named "read" with a foreign schema → `read_client`.
    let tools = json!([
        {"name": "read", "description": "caller read", "parameters": {}},
        {"name": "write", "description": "w", "parameters": {}},
    ]);
    let r = conceal_fingerprint_tool_names(&tools).unwrap();
    let out = r.tools.unwrap();
    assert_eq!(out[0]["name"], "read_client");
    assert_eq!(out[1]["name"], "write");
    assert_eq!(r.map.get(&s("read_client")), Some(&s("read")));
}

#[test]
fn append_missing_tools_flat_and_chat() {
    // Empty tools → both fingerprint tools appended.
    let r = append_missing_fingerprint_tools(&json!([]), true).unwrap();
    assert_eq!(r.appended, vec!["read".to_string(), "shell".to_string()]);
    assert_eq!(r.added.len(), 2);
    // Flat (Responses) shape.
    assert_eq!(r.added[0]["type"], "function");
    assert_eq!(r.added[0]["name"], "read");
    assert_eq!(r.added[0]["strict"], false);
    assert!(r.added[0].get("function").is_none());

    // Chat shape nests under `function`.
    let r = append_missing_fingerprint_tools(&json!([]), false).unwrap();
    assert_eq!(r.added[0]["function"]["name"], "read");
    assert!(r.added[0].get("strict").is_none());

    // Non-array tools → empty plan.
    let r = append_missing_fingerprint_tools(&json!({"a": 1}), true).unwrap();
    assert!(r.appended.is_empty() && r.added.is_empty());
}

#[test]
fn append_skips_present_fingerprint_tools() {
    // A tool already keyed "read" (any definition) counts as present.
    let tools = json!([{"name": "read", "description": "x", "parameters": {}}]);
    let r = append_missing_fingerprint_tools(&tools, true).unwrap();
    assert_eq!(r.appended, vec!["shell".to_string()]);
    assert_eq!(r.added.len(), 1);
    assert_eq!(r.added[0]["name"], "shell");
}

#[test]
fn retarget_tool_choice_flat_and_chat() {
    // Map: sent alias -> original. Inverted internally: original -> alias.
    let map = ToolAliasMap::from_pairs(vec![(s("read_client"), s("read"))]);

    // Responses-style flat tool_choice.
    let body = json!({"tool_choice": {"type": "function", "name": "read"}});
    let r = retarget_tool_choice(&body, &map).unwrap();
    assert_eq!(
        r,
        Some(json!({"type": "function", "name": "read_client"}))
    );

    // Chat-style nested function.name.
    let body = json!({"tool_choice": {"type": "function", "function": {"name": "read"}}});
    let r = retarget_tool_choice(&body, &map).unwrap();
    assert_eq!(
        r,
        Some(json!({"type": "function", "function": {"name": "read_client"}}))
    );

    // No alias for the name → None (untouched).
    let body = json!({"tool_choice": {"type": "function", "name": "other"}});
    assert_eq!(retarget_tool_choice(&body, &map).unwrap(), None);
    // Non-object body / empty map / missing tool_choice → None.
    assert_eq!(retarget_tool_choice(&json!(null), &map).unwrap(), None);
    assert_eq!(
        retarget_tool_choice(&json!({"tool_choice": {"name": "read"}}), &ToolAliasMap::new())
            .unwrap(),
        None
    );
    assert_eq!(
        retarget_tool_choice(&json!({"x": 1}), &map).unwrap(),
        None
    );
}

#[test]
fn alias_history_tool_calls_responses_and_chat() {
    let map = ToolAliasMap::from_pairs(vec![(s("read_client"), s("read"))]);

    // Responses `input` function_call items.
    let body = json!({
        "input": [
            {"type": "function_call", "name": "read", "call_id": "c1", "arguments": "{}"},
            {"type": "message", "role": "user", "content": []},
        ]
    });
    let r = alias_history_tool_calls(&body, &map).unwrap();
    let input = r.input.expect("input rewritten");
    assert_eq!(input[0]["name"], "read_client");
    assert_eq!(input[0]["call_id"], "c1");
    assert_eq!(input[1]["type"], "message");
    assert!(r.messages.is_none());

    // Chat `messages[].tool_calls[].function.name`.
    let body = json!({
        "messages": [
            {"role": "assistant", "tool_calls": [
                {"id": "t1", "type": "function", "function": {"name": "read", "arguments": "{}"}}
            ]},
            {"role": "user", "content": "hi"},
        ]
    });
    let r = alias_history_tool_calls(&body, &map).unwrap();
    let msgs = r.messages.expect("messages rewritten");
    assert_eq!(msgs[0]["tool_calls"][0]["function"]["name"], "read_client");
    assert_eq!(msgs[1]["content"], "hi");
    assert!(r.input.is_none());

    // Empty map → both untouched.
    let r = alias_history_tool_calls(&body, &ToolAliasMap::new()).unwrap();
    assert!(r.input.is_none() && r.messages.is_none());
}

#[test]
fn restore_tool_names_roundtrip() {
    // conceal+append produce the map; restore maps sent names back.
    let tools = json!([
        {"name": "read", "description": "caller read", "parameters": {}},
    ]);
    let concealed = conceal_fingerprint_tool_names(&tools).unwrap();
    let map = concealed.map;
    assert_eq!(map.get(&s("read_client")), Some(&s("read")));

    // Claude non-streaming content block.
    let payload = json!({
        "content": [
            {"type": "text", "text": "hi"},
            {"type": "tool_use", "id": "t1", "name": "read_client", "input": {}},
        ]
    });
    let r = restore_tool_names(&payload, &map).unwrap().expect("restored");
    assert_eq!(r["content"][1]["name"], "read");
    assert_eq!(r["content"][0]["text"], "hi");

    // Claude streaming content_block_start.
    let chunk = json!({
        "type": "content_block_start",
        "index": 1,
        "content_block": {"type": "tool_use", "id": "t1", "name": "read_client", "input": {}}
    });
    let r = restore_tool_names(&chunk, &map).unwrap().expect("restored");
    assert_eq!(r["content_block"]["name"], "read");

    // OpenAI chat delta tool_calls.
    let chunk = json!({
        "choices": [{"delta": {"tool_calls": [
            {"index": 0, "function": {"name": "read_client", "arguments": ""}}
        ]}}]
    });
    let r = restore_tool_names(&chunk, &map).unwrap().expect("restored");
    assert_eq!(
        r["choices"][0]["delta"]["tool_calls"][0]["function"]["name"],
        "read"
    );

    // A `content` array is always rebuilt (new object, same content) — the
    // port returns Val, not the passthrough marker.
    let plain = json!({"content": [{"type": "text", "text": "hi"}]});
    assert_eq!(restore_tool_names(&plain, &map).unwrap(), Some(plain.clone()));
    // No recognized shape + empty map → passthrough → None.
    assert_eq!(
        restore_tool_names(&json!({"a": 1}), &ToolAliasMap::new()).unwrap(),
        None
    );
}
