//! Typed domain tests for the six Devin CLI helpers (source:
//! `rust/executors-devin_cli/oracle.mjs`, staged from
//! `js/9router/open-sse/executors/devin-cli.js`).

use executors_devin_cli::{
    RpcRequest, build_prompt_text, extract_client_tool_results, extract_result_text,
    from_mcp_tool_name, rpc, to_mcp_tool_name,
};
use serde_json::json;

#[test]
fn rpc_line_keeps_json_key_order_and_trailing_newline() {
    let line = rpc(&json!("session/new"), &json!({"cwd": "/tmp"}), Some(&json!(7))).unwrap();
    assert_eq!(
        line,
        "{\"jsonrpc\":\"2.0\",\"method\":\"session/new\",\"params\":{\"cwd\":\"/tmp\"},\"id\":7}\n"
    );
}

#[test]
fn rpc_null_id_is_emitted_but_absent_id_is_not() {
    let request = RpcRequest::new(&json!("m"), &json!({}), Some(&json!(null))).unwrap();
    assert_eq!(request.id.as_deref(), Some("null"));
    assert_eq!(request.to_line(), "{\"jsonrpc\":\"2.0\",\"method\":\"m\",\"params\":{},\"id\":null}\n");
    let none = RpcRequest::new(&json!("m"), &json!({}), None).unwrap();
    assert_eq!(none.to_line(), "{\"jsonrpc\":\"2.0\",\"method\":\"m\",\"params\":{}}\n");
}

#[test]
fn mcp_name_roundtrip() {
    assert_eq!(to_mcp_tool_name(Some(&json!("read_file"))).unwrap(), "mcp_read_file");
    assert_eq!(to_mcp_tool_name(Some(&json!("mcp_read_file"))).unwrap(), "mcp_read_file");
    assert_eq!(from_mcp_tool_name(Some(&json!("mcp_read_file"))).unwrap(), "read_file");
    assert_eq!(from_mcp_tool_name(Some(&json!("read_file"))).unwrap(), "read_file");
    assert!(to_mcp_tool_name(Some(&json!(42))).is_err());
}

#[test]
fn extracts_openai_and_claude_tool_results() {
    let messages = json!([
        {"role": "assistant", "tool_calls": [{"id": "a", "function": {"name": "read"}}]},
        {"role": "tool", "tool_call_id": "a", "content": {"ok": true}},
        {"role": "assistant", "content": [{"type": "tool_use", "id": "b", "name": "write"}]},
        {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "b", "content": "done"}]}
    ]);
    let results = extract_client_tool_results(&messages).unwrap();
    assert_eq!(results.get("mcp_read"), Some(&json!("{\"ok\":true}")));
    assert_eq!(results.get("mcp_write"), Some(&json!("done")));
    assert_eq!(
        results.to_value(),
        json!({"mcp_read": "{\"ok\":true}", "mcp_write": "done"})
    );
}

#[test]
fn later_tool_definition_replaces_earlier_name_for_same_id() {
    let messages = json!([
        {"role": "assistant", "tool_calls": [
            {"id": "x", "function": {"name": "first"}},
            {"id": "x", "function": {"name": "second"}}
        ]},
        {"role": "tool", "tool_call_id": "x", "content": "v"}
    ]);
    assert_eq!(
        extract_client_tool_results(&messages).unwrap().to_value(),
        json!({"mcp_second": "v"})
    );
}

#[test]
fn prompt_text_preserves_sections_and_tool_blocks() {
    let messages = json!([
        {"role": "system", "content": "rules"},
        {"role": "assistant", "content": "hi", "tool_calls": [
            {"id": "1", "function": {"name": "read", "arguments": "{\"a\":1}"}}
        ]},
        {"role": "tool", "tool_call_id": "1", "content": {"x": 1}},
        {"role": "user", "content": [{"type": "text", "text": "again"}]}
    ]);
    assert_eq!(
        build_prompt_text(&messages).unwrap(),
        "[System]\nrules\n\n[Assistant]\nhi\n\n[Tool call read id=1]\n{\"a\":1}\n\n[Tool]\n[Tool result id=1]\n{\"x\":1}\n\n[User]\nagain"
    );
}

#[test]
fn prompt_text_empty_conversation_is_empty_marker() {
    assert_eq!(build_prompt_text(&json!([])).unwrap(), "(empty)");
    assert_eq!(build_prompt_text(&json!([{"role": "user", "content": "  "}])).unwrap(), "(empty)");
}

#[test]
fn prompt_text_reports_js_receiver_type_errors() {
    let error = build_prompt_text(&json!([null])).unwrap_err();
    assert_eq!(error, "Cannot read properties of null (reading 'role')");
    let error = build_prompt_text(&json!([{"role": "assistant", "tool_calls": [null]}])).unwrap_err();
    assert_eq!(error, "Cannot read properties of null (reading 'function')");
}

#[test]
fn result_text_follows_shape_priority() {
    assert_eq!(extract_result_text(Some(&json!({"content": "a", "text": "b"}))).unwrap(), "a");
    assert_eq!(extract_result_text(Some(&json!({"text": "b"}))).unwrap(), "b");
    assert_eq!(extract_result_text(Some(&json!({"message": {"content": "c"}}))).unwrap(), "c");
    assert_eq!(
        extract_result_text(Some(&json!({"messages": [
            {"role": "assistant", "content": "x"},
            {"role": "user", "content": "ignored"},
            {"role": "assistant", "content": 42}
        ]}))).unwrap(),
        "x\n42"
    );
    assert_eq!(extract_result_text(Some(&json!({"content": 5}))).unwrap(), "");
    assert_eq!(extract_result_text(Some(&json!("x"))).unwrap(), "");
    assert_eq!(extract_result_text(Some(&json!([]))).unwrap(), "");
    assert_eq!(
        extract_result_text(Some(&json!(null))).unwrap_err(),
        "Cannot read properties of null (reading 'content')"
    );
}
