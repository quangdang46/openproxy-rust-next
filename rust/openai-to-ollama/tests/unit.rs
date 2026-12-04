//! Typed unit tests for the OpenAI → Ollama request
//! translator (`open-sse/translator/request/openai-to-ollama.js`).

use openai_to_ollama::openai_to_ollama_request;
use serde_json::json;

#[test]
fn recorded_minimal_case() {
    // Recorded: ({"a":{"b":"c"}}, {}, {}) ->
    // {"model":{"a":{"b":"c"}},"messages":{"$undefined":true},"stream":{}}.
    let out = openai_to_ollama_request(&json!({"a": {"b": "c"}}), &json!({}), &json!({}))
        .unwrap();
    assert_eq!(out["model"], json!({"a": {"b": "c"}}));
    assert_eq!(out["stream"], json!({}));
    // messages absent on the body surfaces as the undefined marker.
    assert_eq!(out["messages"], json!({"$undefined": true}));
}
