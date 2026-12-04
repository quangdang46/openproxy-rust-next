//! Typed unit tests for the OpenAI Responses request
//! translators (`open-sse/translator/request/openai-responses.js`).

use openai_responses_request::{
    openai_responses_to_open_ai_request, openai_to_open_ai_responses_request,
};
use serde_json::json;

#[test]
fn responses_to_openai_passthrough_scalars() {
    // Recorded: [0, 0, null, 0] (+ undefined entropy) -> 0.
    let u = openai_responses_request::js::undefined();
    let out = openai_responses_to_open_ai_request(
        &json!(0),
        &json!(0),
        &json!(null),
        &json!(0),
        &u,
    )
    .unwrap();
    assert_eq!(out, json!(0));
}

#[test]
fn responses_to_openai_object_body() {
    // Recorded: args [["a",1], {}, {"a":{"b":"c"}}, {"a":"b"}] -> {}.
    let u = openai_responses_request::js::undefined();
    let out = openai_responses_to_open_ai_request(
        &json!(["a", 1]),
        &json!({}),
        &json!({"a": {"b": "c"}}),
        &json!({"a": "b"}),
        &u,
    )
    .unwrap();
    assert_eq!(out, json!({}));
}

#[test]
fn openai_to_responses_minimal() {
    // Recorded: [{"a":{"b":"c"}}, {}, {"a":{"b":"c"}}, {}] ->
    // {"model":{"a":{"b":"c"}},"input":[],"stream":true,"store":false,"instructions":""}.
    let u = openai_responses_request::js::undefined();
    let out = openai_to_open_ai_responses_request(
        &json!({"a": {"b": "c"}}),
        &json!({}),
        &json!({"a": {"b": "c"}}),
        &json!({}),
        &u,
    )
    .unwrap();
    assert_eq!(
        out,
        json!({
            "model": {"a": {"b": "c"}},
            "input": [],
            "stream": true,
            "store": false,
            "instructions": ""
        })
    );
}
