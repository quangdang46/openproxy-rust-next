//! Typed unit tests for the Cursor→OpenAI passthrough.

use cursor_resp::cursor_to_openai_response as passthrough;
use serde_json::{Value, json};

#[test]
fn falsy_values_map_to_none() {
    for v in [
        Value::Null,
        json!(false),
        json!(0),
        json!(-0.0),
        json!(""),
    ] {
        assert_eq!(passthrough(&v), None, "input {v}");
    }
}

#[test]
fn truthy_values_pass_through_by_reference() {
    for v in [
        json!(true),
        json!(1),
        json!(-1.5),
        json!(" "),
        json!("chat.completion.chunk"),
        json!([]),       // empty array is truthy in JS
        json!({}),       // empty object is truthy in JS
        json!([1, 2]),
        json!({"choices": []}),
    ] {
        assert_eq!(passthrough(&v), Some(&v), "input {v}");
    }
}

#[test]
fn identity_is_preserved_for_nested_chunks() {
    let chunk = json!({
        "id": "chatcmpl-1",
        "object": "chat.completion.chunk",
        "choices": [{"index": 0, "delta": {"content": "hi"}, "finish_reason": null}],
        "usage": null
    });
    assert_eq!(passthrough(&chunk), Some(&chunk));
}
