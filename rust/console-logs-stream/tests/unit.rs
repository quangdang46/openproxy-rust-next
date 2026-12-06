use console_logs_stream::{clear_frame, init_frame, line_frame, lines_frame};
use serde_json::json;

#[test]
fn frames() {
    assert_eq!(init_frame(&[]), None);
    assert_eq!(init_frame(&[json!({"a": 1})]).unwrap(), "data: {\"type\":\"init\",\"logs\":[{\"a\":1}]}\n\n");
    assert_eq!(line_frame("hi"), "data: {\"type\":\"line\",\"line\":\"hi\"}\n\n");
    assert_eq!(lines_frame(&json!([])), None);
    assert_eq!(lines_frame(&json!("x")), None);
    assert_eq!(lines_frame(&json!([1])).unwrap(), "data: {\"type\":\"lines\",\"lines\":[1]}\n\n");
    assert_eq!(clear_frame(), "data: {\"type\":\"clear\"}\n\n");
}
