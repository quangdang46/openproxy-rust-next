//! Domain unit tests for the typed empty-failover API.

use emptyfailover_rs::{
    SseScanState, delta_has_client_content, inspect_sse_line, is_no_retry_finish,
};
use serde_json::{Value, json};

#[test]
fn delta_content_rules() {
    // role / reasoning deliberately do NOT count.
    assert!(!delta_has_client_content(Some(&json!({"role": "assistant"}))));
    assert!(!delta_has_client_content(Some(&json!({"reasoning_content": "thinking"}))));
    assert!(delta_has_client_content(Some(&json!({"content": "hi"}))));
    assert!(delta_has_client_content(Some(&json!({"content": [{"type": "text"}]}))));
    assert!(!delta_has_client_content(Some(&json!({"content": ""}))));
    assert!(!delta_has_client_content(Some(&json!({"content": []}))));
    assert!(delta_has_client_content(Some(&json!({"tool_calls": [{"id": "1"}]}))));
    assert!(!delta_has_client_content(Some(&json!({"tool_calls": []}))));
    assert!(delta_has_client_content(Some(&json!({"output_text": "x"}))));
    // Non-object / absent → false.
    assert!(!delta_has_client_content(None));
    assert!(!delta_has_client_content(Some(&json!("text"))));
    assert!(!delta_has_client_content(Some(&Value::Null)));
}

#[test]
fn inspect_openai_choices_delta() {
    let info = inspect_sse_line(
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}",
    )
    .unwrap();
    assert!(info.content);
    assert_eq!(info.finish_reason, None);

    let info = inspect_sse_line(
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}",
    )
    .unwrap();
    assert!(!info.content);
    assert_eq!(info.finish_reason, Some(json!("stop")));
}

#[test]
fn inspect_claude_and_responses_events() {
    let info = inspect_sse_line(
        "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"yo\"}}",
    )
    .unwrap();
    assert!(info.content);

    let info = inspect_sse_line(
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\"}}",
    )
    .unwrap();
    assert_eq!(info.finish_reason, Some(json!("length")));

    let info = inspect_sse_line("data: {\"type\":\"response.completed\"}").unwrap();
    assert_eq!(info.finish_reason, Some(json!("stop")));

    let info = inspect_sse_line(
        "data: {\"type\":\"response.incomplete\",\"response\":{\"incomplete_details\":{\"reason\":\"max_output_tokens\"}}}",
    )
    .unwrap();
    assert_eq!(info.finish_reason, Some(json!("length")));
}

#[test]
fn inspect_non_data_and_done() {
    for line in ["", ": comment", "event: message", "data: [DONE]", "data: null", "data: 0"] {
        let info = inspect_sse_line(line).unwrap();
        assert!(!info.content, "{line}");
        assert_eq!(info.finish_reason, None, "{line}");
    }
}

#[test]
fn scan_buffers_lines_and_pending() {
    let mut st = SseScanState::new();
    st.scan("data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\ndata: {\"cho")
        .unwrap();
    assert!(st.saw_content);
    assert_eq!(st.pending, "data: {\"cho");

    // Second scan: the caller prepends `state.pending` (as
    // peekStreamForContent does) and completes the line.
    let mut buf = st.pending.clone();
    buf.push_str("ices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n");
    st.scan(&buf).unwrap();
    assert_eq!(st.finish_reason, Some(json!("stop")));
    assert_eq!(st.pending, "");
}

#[test]
fn scan_state_untouched_on_error() {
    let mut st = SseScanState::new();
    st.saw_content = true;
    st.pending = "keep".to_string();
    // choices: 5 → not iterable TypeError mid-scan.
    assert!(st
        .scan("data: {\"choices\":5}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"x\"}}]}\n")
        .is_err());
    assert!(st.saw_content);
    assert_eq!(st.pending, "keep");
}

#[test]
fn no_retry_finish_only_content_filter() {
    assert!(is_no_retry_finish(Some("content_filter")));
    assert!(is_no_retry_finish(Some("CONTENT_FILTER")));
    assert!(!is_no_retry_finish(Some("stop")));
    assert!(!is_no_retry_finish(Some("")));
    assert!(!is_no_retry_finish(None));
}
