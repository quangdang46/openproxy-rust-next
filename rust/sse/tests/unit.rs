//! Typed unit tests for the SSE frame builders.

use sse_rs::{ChatChunkInput, chat_chunk_sse, sse_chunk};
use serde_json::{Map, Value, json};

#[test]
fn sse_chunk_frames_arbitrary_json() {
    assert_eq!(sse_chunk(Some(&json!({"a": "b"}))), "data: {\"a\":\"b\"}\n\n");
    assert_eq!(sse_chunk(Some(&json!("x"))), "data: \"x\"\n\n");
    assert_eq!(sse_chunk(Some(&Value::Null)), "data: null\n\n");
    assert_eq!(sse_chunk(Some(&json!(true))), "data: true\n\n");
    assert_eq!(sse_chunk(Some(&json!([]))), "data: []\n\n");
    // Missing/undefined argument → the literal text `undefined`.
    assert_eq!(sse_chunk(None), "data: undefined\n\n");
}

#[test]
fn sse_chunk_preserves_object_member_order() {
    // preserve_order Map: insertion order like JS objects.
    let mut o = Map::new();
    o.insert("z".into(), json!(1));
    o.insert("a".into(), json!(2));
    assert_eq!(
        sse_chunk(Some(&Value::Object(o))),
        "data: {\"z\":1,\"a\":2}\n\n"
    );
}

#[test]
fn sse_chunk_numbers_use_js_formatting() {
    assert_eq!(sse_chunk(Some(&json!(42.5))), "data: 42.5\n\n");
    assert_eq!(sse_chunk(Some(&json!(1e21))), "data: 1e+21\n\n");
    assert_eq!(
        sse_chunk(Some(&json!({"n": 9007199254740992_i64, "f": 1e21, "t": 0.1, "neg": -7}))),
        "data: {\"n\":9007199254740992,\"f\":1e+21,\"t\":0.1,\"neg\":-7}\n\n"
    );
}

#[test]
fn chat_chunk_sse_builds_openai_chunk() {
    let input = ChatChunkInput {
        id: Some(json!("chatcmpl-1")),
        created: Some(json!(1_700_000_000)),
        model: Some(json!("gpt-4")),
        delta: Some(json!({"role": "assistant", "content": "Hello"})),
        finish_reason: Some(json!("stop")),
    };
    assert_eq!(
        chat_chunk_sse(&input),
        "data: {\"id\":\"chatcmpl-1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hello\"},\"finish_reason\":\"stop\"}]}\n\n"
    );
}

#[test]
fn chat_chunk_sse_omits_undefined_and_defaults_finish_reason() {
    // Empty input: only `object` and `choices` appear; `finish_reason`
    // is always present (JS `finishReason = null` default).
    assert_eq!(
        chat_chunk_sse(&ChatChunkInput::default()),
        "data: {\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"finish_reason\":null}]}\n\n"
    );
    // `delta` absent → omitted; explicit `finish_reason: null` → null.
    let input = ChatChunkInput {
        id: Some(Value::Null), // `"id":null` IS emitted (null ≠ undefined)
        finish_reason: Some(Value::Null),
        ..Default::default()
    };
    assert_eq!(
        chat_chunk_sse(&input),
        "data: {\"id\":null,\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"finish_reason\":null}]}\n\n"
    );
}

#[test]
fn chat_chunk_input_from_value_destructure_semantics() {
    // Missing argument → undefined destructure error.
    assert_eq!(
        ChatChunkInput::from_value(None).unwrap_err(),
        "Cannot destructure property 'id' of 'undefined' as it is undefined."
    );
    // null → null destructure error.
    assert_eq!(
        ChatChunkInput::from_value(Some(&Value::Null)).unwrap_err(),
        "Cannot destructure property 'id' of 'object null' as it is null."
    );
    // Primitives/arrays destructure to all-undefined.
    for v in [json!(5), json!("str"), json!([]), json!(true)] {
        assert_eq!(ChatChunkInput::from_value(Some(&v)).unwrap(), ChatChunkInput::default());
    }
    // Object: only the five named members are picked.
    let input = ChatChunkInput::from_value(Some(&json!({
        "id": "c1", "created": 1, "model": "m",
        "delta": {"content": "x"}, "finishReason": "length",
        "extra": "ignored"
    })))
    .unwrap();
    assert_eq!(input.id, Some(json!("c1")));
    assert_eq!(input.finish_reason, Some(json!("length")));
    // finish_reason output key is snake_case.
    assert!(chat_chunk_sse(&input).contains("\"finish_reason\":\"length\""));
}
