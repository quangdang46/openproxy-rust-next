//! Unit tests for the typed stream-helpers API.

use serde_json::json;
use streamhelpers_rs::*;

#[test]
fn sse_line_parsing() {
    let _ = parse_sse_line(json!("data: {}"), None).unwrap();
    let _ = parse_sse_line(json!(""), None).unwrap();
    let _ = parse_sse_line(json!("event: message"), Some(json!("openai"))).unwrap();
}

#[test]
fn format_sse_openai() {
    let out = format_sse(json!({"a": 1}), json!("openai")).unwrap();
    assert!(out.as_str().unwrap_or("").contains("data:"));
}

#[test]
fn stream_error_bytes() {
    let v = build_stream_error_bytes(json!(500), json!("boom"), json!("openai")).unwrap();
    // returns the {"$bytes": [...]} wire encoding of a Uint8Array
    assert!(v.get("$bytes").is_some());
}

#[test]
fn tool_call_id_repair() {
    let chunk = json!({"choices": [{"delta": {"tool_calls": [{"index": 0}]}}]});
    let seen = json!({"$map": []});
    let _ = ensure_stream_tool_call_ids(chunk, seen).unwrap();
    let _ = fix_invalid_id(json!({"id": "bad id!"})).unwrap();
}
