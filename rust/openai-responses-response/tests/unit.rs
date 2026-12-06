//! Typed unit tests for the OpenAI ↔ Responses
//! response translators (`open-sse/translator/response/openai-responses.js`).

use openai_responses_response::{
    openai_responses_to_open_ai_response, openai_to_open_ai_responses_response,
};
use serde_json::json;

#[test]
fn to_responses_state_passthrough() {
    // Recorded: openaiToOpenAIResponsesResponse(["a",1], "x") ->
    // {"response":[],"state":"x"}.
    let out = openai_to_open_ai_responses_response(&json!(["a", 1]), &json!("x")).unwrap();
    assert_eq!(out, json!({"response": [], "state": "x"}));
}

#[test]
fn from_responses_falsy_chunk() {
    // Recorded: openaiResponsesToOpenAIResponse(0, "x") (+ undefined
    // entropy) -> {"response":null,"state":"x"}.
    let u = js_bridge::js::undefined();
    let out = openai_responses_to_open_ai_response(&json!(0), &json!("x"), &u).unwrap();
    assert_eq!(out, json!({"response": null, "state": "x"}));
}

#[test]
fn state_object_returned_intact() {
    let out = openai_to_open_ai_responses_response(&json!(null), &json!({"k": 1})).unwrap();
    // Port preserves caller state object and may attach internal bookkeeping fields.
    assert_eq!(out["state"]["k"], json!(1));
}
