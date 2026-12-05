//! Typed unit tests for the OpenAI → Antigravity
//! response translator (`open-sse/translator/response/openai-to-antigravity.js`).

use openai_to_antigravity::openai_to_antigravity_response;
use serde_json::json;

#[test]
fn falsy_chunk_returns_null_response() {
    // Recorded: (null, {"a":"b"}, []) -> {"response":null,"state":{"a":"b"}}.
    let out =
        openai_to_antigravity_response(&json!(null), &json!({"a": "b"}), &json!([])).unwrap();
    assert_eq!(out, json!({"response": null, "state": {"a": "b"}}));
}

#[test]
fn null_entropy_throws_on_now() {
    // The oracle evaluates `entropy.now` eagerly — null entropy throws
    // even for falsy chunks.
    let out = openai_to_antigravity_response(&json!(null), &json!(null), &json!(null));
    assert!(out.is_err());
}
