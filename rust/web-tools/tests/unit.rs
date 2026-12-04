//! Typed unit tests for the `webtools-rs` API.

use serde_json::json;
use webtools_rs::{
    Entropy, RequestedToolName, StripRange, ToolFinishReason, build_tool_aware_result,
    get_requested_tool_names, parse_loose_json_object, parse_tool_calls_from_text,
    prepare_tool_messages, resolve_requested_tool_name, serialize_tools_to_prompt,
    strip_ranges, to_arguments_string,
};

fn tools() -> serde_json::Value {
    json!([
        {"type": "function", "function": {"name": "get_weather", "description": "Get weather", "parameters": {"type": "object"}}},
        {"type": "function", "function": {"name": "get_weather", "description": "dup"}},
        {"type": "function", "function": {"name": "  "}},
        {"foo": "bar"}
    ])
}

#[test]
fn requested_tool_names_dedup_and_normalize() {
    let names = get_requested_tool_names(&tools());
    assert_eq!(names.len(), 1);
    assert_eq!(names[0].original, "get_weather");
    assert_eq!(names[0].normalized, "getweather");
    // Non-array input → empty, like the JS original.
    assert!(get_requested_tool_names(&json!(null)).is_empty());
    assert!(get_requested_tool_names(&json!("x")).is_empty());
}

fn names_value(names: &[RequestedToolName]) -> serde_json::Value {
    serde_json::Value::Array(names.iter().map(RequestedToolName::to_value).collect())
}

#[test]
fn resolve_requested_tool_name_exact_and_miss() {
    let names = get_requested_tool_names(&tools());
    let req = names_value(&names);
    // Exact match wins outright.
    assert_eq!(
        resolve_requested_tool_name("get_weather", &req).unwrap(),
        Some("get_weather".to_string())
    );
    // Empty requested list echoes the emitted name.
    assert_eq!(
        resolve_requested_tool_name("anything", &serde_json::json!([])).unwrap(),
        Some("anything".to_string())
    );
    // Unrelated name scores below threshold → None.
    assert_eq!(
        resolve_requested_tool_name("zzz_unrelated", &req).unwrap(),
        None
    );
}

#[test]
fn loose_json_object_parses_and_rejects() {
    assert_eq!(
        parse_loose_json_object(r#"{"a":1}"#).unwrap(),
        Some(json!({"a": 1}))
    );
    // Code fences are stripped.
    assert_eq!(
        parse_loose_json_object("```json\n{\"a\":1}\n```").unwrap(),
        Some(json!({"a": 1}))
    );
    assert_eq!(parse_loose_json_object("not json").unwrap(), None);
    // Non-object JSON parses but maps to None (JS returns null).
    assert_eq!(parse_loose_json_object("[1,2]").unwrap(), None);
}

#[test]
fn strip_ranges_removes_block() {
    let text = "before\n<tool>{}</tool>\nafter";
    // Range covering the whole middle line.
    let start = text.find("<tool>").unwrap() as f64;
    let end = text.find("</tool>").unwrap() as f64 + "</tool>".len() as f64;
    let out = strip_ranges(text, &[StripRange { start, end }]).unwrap();
    assert!(!out.contains("<tool>"));
    assert!(out.contains("before"));
    assert!(out.contains("after"));
    // Empty ranges → trimmed text.
    assert_eq!(strip_ranges("  hi  ", &[]).unwrap(), "hi");
}

#[test]
fn arguments_string_normalizes() {
    assert_eq!(to_arguments_string(&json!({"a": 1})).unwrap(), "{\"a\":1}");
    // Already-a-string that parses as an object is re-canonicalized.
    assert_eq!(
        to_arguments_string(&json!("{\"a\": 1}")).unwrap(),
        "{\"a\":1}"
    );
    // Non-JSON string passes through verbatim.
    assert_eq!(
        to_arguments_string(&json!("plain text")).unwrap(),
        "plain text"
    );
    // undefined → "{}".
    assert_eq!(
        to_arguments_string(&serde_json::json!({"$undefined": true})).unwrap(),
        "{}"
    );
}

#[test]
fn serialize_prompt_requires_nonce() {
    assert_eq!(serialize_tools_to_prompt(&tools(), None).unwrap(), "");
    let out = serialize_tools_to_prompt(
        &tools(),
        Some(&Entropy::new(Some("sekret".into()), None)),
    )
    .unwrap();
    assert!(out.contains("_nonce"));
    assert!(out.contains("sekret"));
    assert!(out.contains("get_weather"));
    // No usable tools → "".
    assert_eq!(serialize_tools_to_prompt(&json!([]), None).unwrap(), "");
}

#[test]
fn parse_tool_calls_finds_blocks() {
    let text = "Let me check.\n<tool>{\"name\":\"get_weather\",\"arguments\":{\"city\":\"Oslo\"}}</tool>\nDone.";
    let parsed = parse_tool_calls_from_text(
        text,
        None,
        &tools(),
        Some(&Entropy::new(Some("n".into()), None)),
    )
    .unwrap();
    let calls = parsed.tool_calls.expect("expected tool calls");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].id, "call_0");
    assert_eq!(calls[0].kind, "function");
    assert_eq!(calls[0].function.name, "get_weather");
    assert_eq!(calls[0].function.arguments, "{\"city\":\"Oslo\"}");
    assert!(!parsed.content.contains("<tool>"));
    assert!(parsed.content.contains("Done."));
}

#[test]
fn parse_tool_calls_wrong_nonce_is_text() {
    let text = "<tool>{\"name\":\"get_weather\",\"arguments\":{},\"_nonce\":\"WRONG\"}</tool>";
    let parsed = parse_tool_calls_from_text(
        text,
        None,
        &tools(),
        Some(&Entropy::new(Some("right".into()), None)),
    )
    .unwrap();
    assert!(parsed.tool_calls.is_none());
    assert!(parsed.content.contains("<tool>"));
}

#[test]
fn prepare_messages_without_tools_is_passthrough() {
    let body = json!({"model": "x"});
    let messages = json!([{"role": "user", "content": "hi"}]);
    let out = prepare_tool_messages(&body, &messages, None).unwrap();
    assert!(!out.has_tools);
    assert_eq!(out.effective_messages, messages);
}

#[test]
fn prepare_messages_appends_system_prompt() {
    let body = json!({"tools": [{"type":"function","function":{"name":"f","description":"d","parameters":{}}}]});
    let messages = json!([{"role": "user", "content": "hi"}]);
    let out = prepare_tool_messages(
        &body,
        &messages,
        Some(&Entropy::new(Some("n".into()), None)),
    )
    .unwrap();
    assert!(out.has_tools);
    let arr = out.effective_messages.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[1]["role"], "system");
    assert!(arr[1]["content"].as_str().unwrap().contains("Available tools:"));
}

#[test]
fn tool_aware_result_stop_and_tool_calls() {
    let text = "plain answer";
    let out = build_tool_aware_result(
        &json!(text),
        &tools(),
        None,
        Some(&Entropy::new(Some("n".into()), Some(1700000000000.0))),
    )
    .unwrap();
    assert_eq!(out.finish_reason, ToolFinishReason::Stop);
    assert!(out.tool_calls.is_none());

    let text2 = "<tool>{\"name\":\"get_weather\",\"arguments\":{}}</tool>";
    let out2 = build_tool_aware_result(
        &json!(text2),
        &tools(),
        None,
        Some(&Entropy::new(Some("n".into()), Some(1700000000000.0))),
    )
    .unwrap();
    assert_eq!(out2.finish_reason, ToolFinishReason::ToolCalls);
    assert_eq!(out2.tool_calls.as_ref().unwrap().len(), 1);
}

#[test]
fn requested_tool_name_roundtrip_shape() {
    let n = RequestedToolName {
        original: "Foo_Bar".into(),
        normalized: "foobar".into(),
    };
    assert_eq!(n.original, "Foo_Bar");
}
