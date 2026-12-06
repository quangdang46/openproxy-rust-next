//! Expectations from `ollamaTransform.js` transform closure.

use ollama_transform::OllamaTransform;

#[test]
fn content_and_done_lines() {
    let mut t = OllamaTransform::new("gpt-5");
    let out = t.push("data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n");
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("\"content\":\"Hi\""));
    assert!(out[0].contains("\"done\":false"));
    let stopped = t.push("data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n");
    assert_eq!(stopped.len(), 1);
    assert!(stopped[0].contains("\"done\":true"));
    let done = t.push("data: [DONE]\n");
    assert_eq!(done.len(), 1);
    assert!(t.flush().contains("\"done\":true"));
}

#[test]
fn partial_lines_buffer_until_newline() {
    let mut t = OllamaTransform::new("m");
    assert!(t.push("data: {\"choices\":[{\"delta\":{\"content\":\"A").is_empty());
    let out = t.push("B\"}}]}\n");
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("AB"));
}

#[test]
fn tool_calls_accumulate_and_flush_on_finish() {
    let mut t = OllamaTransform::new("m");
    t.push("data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"get_\",\"arguments\":\"{\"}}]}}]}\n");
    let out = t.push("data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"weather\",\"arguments\":\"\\\"x\\\":1}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n");
    assert_eq!(out.len(), 1);
    assert!(out[0].contains("get_weather"));
    assert!(out[0].contains("\"tool_calls\""));
}
