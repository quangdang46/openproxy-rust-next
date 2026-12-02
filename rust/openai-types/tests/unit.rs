//! Typed unit tests for the shared OpenAI domain types.

use openai_types::{
    CHAT_COMPLETION_CHUNK, Chunk, Choice, Delta, FinishReason, Message, ToolCall,
    ToolCallFunction, Usage, UsageDetails,
};
use serde_json::{Map, json};

#[test]
fn finish_reason_serializes_as_bare_string() {
    assert_eq!(
        serde_json::to_string(&FinishReason::stop()).unwrap(),
        "\"stop\""
    );
    assert_eq!(FinishReason::TOOL_CALLS, "tool_calls");
    let fr: FinishReason = serde_json::from_str("\"end_turn\"").unwrap();
    assert_eq!(fr.as_str(), "end_turn");
    assert_eq!(FinishReason::from("max_tokens").to_string(), "max_tokens");
}

#[test]
fn usage_deserializes_mixed_provider_shapes() {
    // Chat-completions shape.
    let u: Usage = serde_json::from_value(json!({
        "prompt_tokens": 10,
        "completion_tokens": 5,
        "total_tokens": 15,
        "prompt_tokens_details": {"cached_tokens": 3}
    }))
    .unwrap();
    assert_eq!(u.prompt_tokens, Some(10));
    assert_eq!(u.total_tokens, Some(15));
    assert_eq!(
        u.prompt_tokens_details.as_ref().unwrap().cached_tokens,
        Some(3)
    );

    // Responses-API + Anthropic cache shape, unknown members preserved.
    let u: Usage = serde_json::from_value(json!({
        "input_tokens": 7,
        "output_tokens": 2,
        "cache_read_input_tokens": 4,
        "cache_creation_input_tokens": 1,
        "prompt_eval_count": 99
    }))
    .unwrap();
    assert_eq!(u.input_tokens, Some(7));
    assert_eq!(u.output_tokens, Some(2));
    assert_eq!(u.cache_read_input_tokens, Some(4));
    assert_eq!(u.cache_creation_input_tokens, Some(1));
    assert_eq!(u.extra.get("prompt_eval_count"), Some(&json!(99)));
}

#[test]
fn chunk_round_trips_with_delta_tool_calls() {
    let chunk = Chunk {
        id: Some("chatcmpl-1".into()),
        object: Some(CHAT_COMPLETION_CHUNK.into()),
        created: Some(1_700_000_000),
        model: Some("gpt-4".into()),
        choices: vec![Choice {
            index: Some(0),
            delta: Some(Delta {
                tool_calls: Some(vec![ToolCall {
                    index: Some(0),
                    id: Some("call_1".into()),
                    kind: Some("function".into()),
                    function: Some(ToolCallFunction {
                        name: Some("get_weather".into()),
                        arguments: Some("{\"ci".into()),
                        extra: Map::new(),
                    }),
                    extra: Map::new(),
                }]),
                ..Default::default()
            }),
            finish_reason: None,
            ..Default::default()
        }],
        usage: None,
        extra: Map::new(),
    };

    let v = serde_json::to_value(&chunk).unwrap();
    let back: Chunk = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(back, chunk);

    // Wire shape matches the OpenAI chunk layout.
    assert_eq!(v["object"], json!("chat.completion.chunk"));
    assert_eq!(v["choices"][0]["delta"]["tool_calls"][0]["type"], "function");
    assert_eq!(
        v["choices"][0]["delta"]["tool_calls"][0]["function"]["arguments"],
        "{\"ci"
    );
    // Absent optionals are omitted, not null.
    assert!(v.get("usage").is_none());
    assert!(v["choices"][0].get("finish_reason").is_none());
}

#[test]
fn message_and_usage_details_round_trip() {
    let msg = Message {
        role: Some("assistant".into()),
        content: Some(json!("hi")),
        tool_calls: Some(vec![ToolCall {
            id: Some("call_9".into()),
            kind: Some("function".into()),
            function: Some(ToolCallFunction {
                name: Some("f".into()),
                arguments: Some("{}".into()),
                extra: Map::new(),
            }),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let v = serde_json::to_value(&msg).unwrap();
    assert_eq!(v["content"], json!("hi"));
    // Explicit `content: null` collapses to absent (serde Option semantics —
    // documented in the crate docs).
    let nulled: Message =
        serde_json::from_value(json!({"role": "assistant", "content": null})).unwrap();
    assert_eq!(nulled.content, None);
    let back: Message = serde_json::from_value(v).unwrap();
    assert_eq!(back, msg);

    let d = UsageDetails {
        reasoning_tokens: Some(4),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&d).unwrap(), json!({"reasoning_tokens": 4}));
}

#[test]
fn extra_members_survive_round_trip() {
    let mut extra = Map::new();
    extra.insert("provider_specific_fields".into(), json!({"x": 1}));
    let chunk = Chunk {
        extra,
        ..Default::default()
    };
    let v = serde_json::to_value(&chunk).unwrap();
    assert_eq!(v["provider_specific_fields"], json!({"x": 1}));
    let back: Chunk = serde_json::from_value(v).unwrap();
    assert_eq!(back.extra["provider_specific_fields"], json!({"x": 1}));
}

#[test]
fn empty_chunk_serializes_minimally() {
    let v = serde_json::to_value(Chunk::default()).unwrap();
    assert_eq!(v, json!({"choices": []}));
}
