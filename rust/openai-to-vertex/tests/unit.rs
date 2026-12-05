//! Typed unit tests for `openai_to_vertex_request`.

use openai_to_vertex::openai_to_vertex_request;
use serde_json::{Value, json};

fn translate(model: Value, body: Value) -> Result<Value, String> {
    openai_to_vertex_request(&model, &body, &Value::Null, &Value::Null, &Value::Null)
}

#[test]
fn minimal_body_produces_vertex_shape() {
    let out = translate(json!("gemini-2.5-pro"), json!({"messages": []})).unwrap();
    assert!(out.get("contents").is_some());
    assert!(out.get("generationConfig").is_some());
    assert!(out.get("safetySettings").is_some());
}

#[test]
fn null_body_throws_like_js() {
    // Recorded corpus: `body: null` → JS TypeError reading
    // `body.temperature` inside the gemini translation.
    let err = translate(Value::Null, Value::Null).unwrap_err();
    assert!(
        err.contains("temperature") || err.contains("null"),
        "unexpected error: {err}"
    );
}

#[test]
fn translation_is_deterministic_with_staged_entropy() {
    // The staged `entropy` contract ({now, uuids, rands, thoughtSigs})
    // makes every draw deterministic; the same input + entropy must
    // produce identical output across calls. (Entropy shape per
    // `openai-to-gemini-request` port module docs; values taken from
    // the recorded corpus.)
    let entropy = json!({
        "now": 1767225600000i64,
        "uuids": [
            "11111111-2222-4333-8444-555555555555",
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            "01234567-89ab-4cde-8f01-23456789abcd",
            "fedcba98-7654-4210-8fed-cba987654321",
            "99999999-8888-4777-8666-555544443333",
            "12345678-1234-4234-8234-123456789012",
            "abcdef01-2345-4678-89ab-cdef01234567",
            "0f1e2d3c-4b5a-4978-8a9b-0c1d2e3f4a5b"
        ],
        "rands": [0.1, 0.9, 0.5, 0.3, 0.7, 0.2, 0.8, 0.4],
        "thoughtSigs": {}
    });
    let body = json!({
        "messages": [
            {"role": "user", "content": "hi"},
            {"role": "assistant", "content": "hello"}
        ]
    });
    let t = |b: &Value| {
        openai_to_vertex_request(
            &json!("gemini-2.5-pro"),
            b,
            &Value::Null,
            &Value::Null,
            &entropy,
        )
    };
    let a = t(&body).unwrap();
    let b = t(&body).unwrap();
    assert_eq!(a, b);
}
