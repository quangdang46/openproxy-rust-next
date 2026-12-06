//! Typed tests; expectations pinned to `cases.jsonl` rows.

use chat_core::{build_request_detail, extract_request_config, extract_usage_from_response, format_done_line, parse_sse_to_open_ai_response, translate_non_streaming_response};
use serde_json::json;

#[test]
fn translate_array_passthrough() {
    // Corpus row 1: translateNonStreamingResponse(["a",1], true, true, {a:{b:c}}) -> ["a",1]
    assert_eq!(translate_non_streaming_response(&json!(["a", 1]), &json!(true), &json!(true), Some(&json!({"a": {"b": "c"}}))).unwrap(), json!(["a", 1]));
}

#[test]
fn extract_config_and_usage() {
    // Corpus rows: extractRequestConfig(["a",1], true) -> {messages:[], model:$undefined, stream:true};
    // extractUsageFromResponse({a:b}) -> null
    let out = extract_request_config(&json!(["a", 1]), &json!(true)).unwrap();
    assert_eq!(out["messages"], json!([]));
    assert_eq!(out["stream"], json!(true));
    assert_eq!(extract_usage_from_response(&json!({"a": "b"})).unwrap(), serde_json::Value::Null);
}

#[test]
fn build_detail_null_errors_and_done_line() {
    // Corpus rows: buildRequestDetail(null, []) -> "Cannot read properties of null (reading 'provider')";
    // formatDoneLine(true) -> "DONE 0ms · IN 0 · OUT 0"
    let err = build_request_detail(&json!(null), Some(&json!([]))).unwrap_err();
    assert!(err.contains("provider"), "err={err}");
    assert_eq!(format_done_line(&json!(true)).unwrap(), json!("DONE 0ms · IN 0 · OUT 0"));
}

#[test]
fn parse_sse_object_is_null() {
    // Corpus row: parseSSEToOpenAIResponse({a:b}, []) -> null
    assert_eq!(parse_sse_to_open_ai_response(&json!({"a": "b"}), &json!([])).unwrap(), serde_json::Value::Null);
}
