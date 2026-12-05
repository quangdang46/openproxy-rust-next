//! Typed tests for the Trae query flattening domain.

use executors_trae::{
    Message, MessageContent, MessagePart, MessageRole, flatten_query, flatten_query_value,
};
use serde_json::{Value, json};

fn query(messages: &[Message]) -> Value {
    serde_json::from_str(&flatten_query(messages)).expect("query is JSON")
}

#[test]
fn empty_and_plain_content() {
    assert_eq!(
        flatten_query(&[]),
        r#"[{"type":"text","data":{"content":""}}]"#
    );
    assert_eq!(
        flatten_query(&[Message::new(
            MessageContent::String("hello".into()),
            MessageRole::Other,
        )]),
        r#"[{"type":"text","data":{"content":"hello"}}]"#
    );
}

#[test]
fn role_prefixes_and_join() {
    let messages = [
        Message::new(MessageContent::String("a".into()), MessageRole::System),
        Message::new(MessageContent::String("b".into()), MessageRole::Assistant),
        Message::new(MessageContent::String("c".into()), MessageRole::Other),
    ];
    assert_eq!(
        flatten_query(&messages),
        r#"[{"type":"text","data":{"content":"[System]\na\n\n[Assistant]\nb\n\nc"}}]"#
    );
}

#[test]
fn content_parts_stringify_text_and_drop_the_rest() {
    let content = MessageContent::Parts(vec![
        MessagePart::Text("a".into()),
        MessagePart::from_value(&json!({"text": 42})),
        MessagePart::from_value(&json!({"text": null})),
        MessagePart::from_value(&json!(false)),
        MessagePart::from_value(&json!({"other": 1})),
    ]);
    let out = query(&[Message::new(content, MessageRole::Other)]);
    assert_eq!(out[0]["data"]["content"], json!("a42"));
}

#[test]
fn string_coercion_uses_v8_number_formatting() {
    let out = query(&[Message::new(
        MessageContent::Parts(vec![
            MessagePart::from_value(&json!({"text": 1e21})),
            MessagePart::from_value(&json!({"text": [1, 2]})),
            MessagePart::from_value(&json!({"text": true})),
        ]),
        MessageRole::Other,
    )]);
    assert_eq!(out[0]["data"]["content"], json!("1e+21[1,2]true"));
}

#[test]
fn json_escaping_matches_stringify() {
    let text = "quote \" slash \\ tab\t newline\n é";
    let raw = flatten_query(&[Message::new(
        MessageContent::String(text.into()),
        MessageRole::Other,
    )]);
    assert_eq!(
        raw,
        r#"[{"type":"text","data":{"content":"quote \" slash \\ tab\t newline\n é"}}]"#
    );
    let out: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(out[0]["data"]["content"], json!(text));
}

#[test]
fn body_edge_decodes_plain_json_messages() {
    let input = json!([
        {"role": "system", "content": [{"text": "you are helpful"}]},
        {"role": "assistant", "content": "prior answer"},
        {"role": "user", "content": [{"type": "text", "text": "question"}]}
    ]);
    let out: Value = serde_json::from_str(&flatten_query_value(&input).unwrap()).unwrap();
    assert_eq!(
        out[0]["data"]["content"],
        json!("[System]\nyou are helpful\n\n[Assistant]\nprior answer\n\nquestion")
    );
}

#[test]
fn non_iterable_messages_report_js_error() {
    for bad in [json!({}), json!(null), json!(0), json!(true), json!({"a": "b"})] {
        assert_eq!(
            flatten_query_value(&bad).unwrap_err(),
            "messages is not iterable",
            "input {bad}"
        );
    }
    // Strings are iterable in JS: each code point becomes a message with
    // no `content`/`role`, hence an empty flattened content.
    let out = flatten_query_value(&Value::String("x".into())).unwrap();
    assert_eq!(out, r#"[{"type":"text","data":{"content":""}}]"#);
}

#[test]
fn typed_message_decode_rejects_null_receivers() {
    assert_eq!(
        Message::from_value(&json!(null)).unwrap_err(),
        "Cannot read properties of null (reading 'content')"
    );
    assert_eq!(
        Message::from_value(&json!({"content": null})).unwrap_err(),
        "Cannot read properties of null (reading 'role')"
    );
}

#[test]
fn falsy_text_values_follow_nullish_semantics() {
    let out = query(&[Message::new(
        MessageContent::Parts(vec![
            MessagePart::from_value(&json!({"text": 0})),
            MessagePart::from_value(&json!({"text": false})),
            MessagePart::from_value(&json!({"text": ""})),
        ]),
        MessageRole::Other,
    )]);
    assert_eq!(out[0]["data"]["content"], json!("0false"));
}
