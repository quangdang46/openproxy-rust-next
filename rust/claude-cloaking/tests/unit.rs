//! Typed unit tests for the real `claude-cloaking` API.

use claude_cloaking_rs::*;
use serde_json::{Value, json};

fn map_of(pairs: &[(&str, &str)]) -> ToolNameMap {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect()
}

#[test]
fn session_id_plain() {
    assert_eq!(
        extract_claude_session_id_from_user_id("claude:abc-123"),
        Some("abc-123".into())
    );
    // Case-insensitive prefix.
    assert_eq!(
        extract_claude_session_id_from_user_id("CLAUDE:  sess  "),
        Some("sess".into())
    );
    // No prefix → whole string trimmed.
    assert_eq!(
        extract_claude_session_id_from_user_id("  plain-id  "),
        Some("plain-id".into())
    );
    // Empty / whitespace-only → None.
    assert_eq!(extract_claude_session_id_from_user_id(""), None);
    assert_eq!(extract_claude_session_id_from_user_id("   "), None);
    assert_eq!(extract_claude_session_id_from_user_id("claude:"), None);
}

#[test]
fn session_id_json_user_id() {
    let uid = r#"{"device_id":"d","account_uuid":"u","session_id":"claude:sess-1"}"#;
    assert_eq!(
        extract_claude_session_id_from_user_id(uid),
        Some("sess-1".into())
    );
    // session_id non-string / missing / bad JSON → None.
    assert_eq!(
        extract_claude_session_id_from_user_id(r#"{"session_id":42}"#),
        None
    );
    assert_eq!(
        extract_claude_session_id_from_user_id(r#"{"other":"x"}"#),
        None
    );
    assert_eq!(extract_claude_session_id_from_user_id("{bad json"), None);
    assert_eq!(
        extract_claude_session_id_from_user_id(r#"{"session_id":"  "}"#),
        None
    );
}

#[test]
fn decloak_tool_names_restores() {
    let body = json!({
        "model": "claude-x",
        "content": [
            {"type": "text", "text": "hi"},
            {"type": "tool_use", "id": "t1", "name": "Bash_ide", "input": {}},
            {"type": "tool_use", "id": "t2", "name": "Custom_ide", "input": {}},
            {"type": "tool_use", "id": "t3", "name": "Unmapped", "input": {}},
        ]
    });
    let map = map_of(&[("Bash_ide", "Bash"), ("Custom_ide", "MyTool")]);
    let out = decloak_tool_names(&body, Some(&map)).unwrap();
    assert_eq!(out["content"][1]["name"], "Bash");
    assert_eq!(out["content"][2]["name"], "MyTool");
    // No map entry and no _ide suffix → unchanged.
    assert_eq!(out["content"][3]["name"], "Unmapped");
    // Other fields preserved.
    assert_eq!(out["model"], "claude-x");
}

#[test]
fn decloak_tool_names_suffix_fallback() {
    let body = json!({"content": [{"type": "tool_use", "name": "Foo_ide"}]});
    // No map at all → strip suffix.
    let out = decloak_tool_names(&body, None).unwrap();
    assert_eq!(out["content"][0]["name"], "Foo");
    // "Bash_ide" is not itself a CC default-tool name → strips to "Bash"
    // (the port's default-tool check compares the full, suffixed name).
    let body = json!({"content": [{"type": "tool_use", "name": "Bash_ide"}]});
    let out = decloak_tool_names(&body, None).unwrap();
    assert_eq!(out["content"][0]["name"], "Bash");
    // content not an array → passthrough.
    assert!(decloak_tool_names(&json!({"content": "x"}), None).is_none());
    assert!(decloak_tool_names(&json!({}), None).is_none());
}

#[test]
fn decloak_stream_chunk_restores() {
    let chunk = json!({
        "type": "content_block_start",
        "index": 0,
        "content_block": {"type": "tool_use", "id": "t", "name": "Read_ide", "input": {}}
    });
    let map = map_of(&[("Read_ide", "Read")]);
    let out = decloak_stream_chunk(&chunk, Some(&map)).unwrap();
    assert_eq!(out["content_block"]["name"], "Read");
    assert_eq!(out["type"], "content_block_start");

    // Fallback strip without map.
    let chunk = json!({
        "type": "content_block_start",
        "content_block": {"type": "tool_use", "name": "Glob_ide"}
    });
    let out = decloak_stream_chunk(&chunk, None).unwrap();
    assert_eq!(out["content_block"]["name"], "Glob");

    // Passthrough cases.
    assert!(decloak_stream_chunk(&Value::Null, None).is_none());
    assert!(decloak_stream_chunk(&json!("str"), None).is_none());
    assert!(decloak_stream_chunk(&json!({"type": "content_block_delta"}), None).is_none());
    assert!(
        decloak_stream_chunk(
            &json!({"type": "content_block_start", "content_block": {"type": "text", "name": "X_ide"}}),
            None
        )
        .is_none()
    );
    // Unmapped, unsuffixed name → passthrough.
    assert!(
        decloak_stream_chunk(
            &json!({"type": "content_block_start", "content_block": {"type": "tool_use", "name": "Plain"}}),
            None
        )
        .is_none()
    );
}
