//! Hand-written typed tests for `antigravity_to_openai_request` covering
//! the semantics of `open-sse/translator/request/antigravity-to-openai.js`
//! (see `.antigravity-to-openai.orig.js`). The 211-case recorded corpus
//! replay lives in `tests/recorded.rs`.

use antigravity_to_openai_request::antigravity_to_openai_request;
use serde_json::{Value, json};

fn call(model: Value, body: Value, stream: Value) -> Result<Value, String> {
    antigravity_to_openai_request(model, body, stream)
}

#[test]
fn null_body_throws_like_js() {
    // `body.request` on null → TypeError, surfaced as Err.
    assert!(call(json!("m"), Value::Null, json!(true)).is_err());
    // `undefined` (the {"$undefined":true} wire marker) likewise.
    assert!(call(json!("m"), json!({"$undefined": true}), json!(true)).is_err());
}

#[test]
fn minimal_body_passthrough() {
    let out = call(json!("gemini-2.5-pro"), json!({}), json!(true)).unwrap();
    assert_eq!(
        out,
        json!({"model": "gemini-2.5-pro", "messages": [], "stream": true})
    );
}

#[test]
fn body_without_request_wrapper_uses_body_directly() {
    // `const req = body.request || body` — a plain body is used as `req`.
    let out = call(
        json!("m"),
        json!({"generationConfig": {"temperature": 0.5}}),
        json!(false),
    )
    .unwrap();
    assert_eq!(out["temperature"], json!(0.5));
    assert_eq!(out["stream"], json!(false));
}

#[test]
fn generation_config_maps_fields() {
    let out = call(
        json!("m"),
        json!({"request": {"generationConfig": {
            "maxOutputTokens": 100,
            "temperature": 0.7,
            "topP": 0.9,
            "topK": 40
        }}}),
        json!(null),
    )
    .unwrap();
    // adjustMaxTokens: 100, no tools → stays 100 (floor is 32000 only
    // when tools are present).
    assert_eq!(out["max_tokens"], json!(100));
    assert_eq!(out["temperature"], json!(0.7));
    assert_eq!(out["top_p"], json!(0.9));
    assert_eq!(out["top_k"], json!(40));
}

#[test]
fn tools_raise_low_max_tokens_to_floor() {
    let out = call(
        json!("m"),
        json!({"request": {
            "generationConfig": {"maxOutputTokens": 100},
            "tools": [{"functionDeclarations": [{"name": "f"}]}]
        }}),
        json!(null),
    )
    .unwrap();
    assert_eq!(out["max_tokens"], json!(32000));
}

#[test]
fn thinking_budget_maps_to_reasoning_effort() {
    // budgetToEffort: <=2048 low, <=16384 medium, else high.
    for (budget, effort) in [(1000, "low"), (5000, "medium"), (40000, "high")] {
        let out = call(
            json!("m"),
            json!({"request": {"generationConfig": {
                "thinkingConfig": {"thinkingBudget": budget}
            }}}),
            json!(null),
        )
        .unwrap();
        assert_eq!(out["reasoning_effort"], json!(effort), "budget={budget}");
    }
    // Falsy/zero budget → no reasoning_effort.
    let out = call(
        json!("m"),
        json!({"request": {"generationConfig": {
            "thinkingConfig": {"thinkingBudget": 0}
        }}}),
        json!(null),
    )
    .unwrap();
    assert!(out.get("reasoning_effort").is_none());
}

#[test]
fn system_instruction_becomes_system_message() {
    let out = call(
        json!("m"),
        json!({"request": {"systemInstruction": {"parts": [{"text": "be nice"}]}}}),
        json!(null),
    )
    .unwrap();
    assert_eq!(
        out["messages"][0],
        json!({"role": "system", "content": "be nice"})
    );
}

#[test]
fn user_text_content_collapses_to_string() {
    // Single text part → collapseTextParts returns the raw `.text`.
    let out = call(
        json!("m"),
        json!({"request": {"contents": [
            {"role": "user", "parts": [{"text": "hello"}]}
        ]}}),
        json!(null),
    )
    .unwrap();
    assert_eq!(
        out["messages"],
        json!([{"role": "user", "content": "hello"}])
    );
}

#[test]
fn model_role_maps_to_assistant() {
    let out = call(
        json!("m"),
        json!({"request": {"contents": [
            {"role": "model", "parts": [{"text": "hi there"}]}
        ]}}),
        json!(null),
    )
    .unwrap();
    assert_eq!(out["messages"][0]["role"], json!("assistant"));
}

#[test]
fn function_call_becomes_tool_call() {
    let out = call(
        json!("m"),
        json!({"request": {"contents": [
            {"role": "model", "parts": [
                {"functionCall": {"name": "get_weather", "args": {"city": "Hanoi"}}}
            ]}
        ]}}),
        json!(null),
    )
    .unwrap();
    let msg = &out["messages"][0];
    assert_eq!(msg["role"], json!("assistant"));
    assert_eq!(msg["tool_calls"][0]["id"], json!("call_get_weather"));
    assert_eq!(
        msg["tool_calls"][0]["function"]["name"],
        json!("get_weather")
    );
    assert_eq!(
        msg["tool_calls"][0]["function"]["arguments"],
        json!("{\"city\":\"Hanoi\"}")
    );
}

#[test]
fn function_declarations_become_openai_tools() {
    let out = call(
        json!("m"),
        json!({"request": {"tools": [{"functionDeclarations": [
            {"name": "f", "description": "d",
             "parameters": {"type": "OBJECT", "properties": {"A": {"type": "STRING"}}}}
        ]}]}}),
        json!(null),
    )
    .unwrap();
    assert_eq!(
        out["tools"],
        json!([{"type": "function", "function": {
            "name": "f",
            "description": "d",
            "parameters": {"type": "object", "properties": {"A": {"type": "string"}}}
        }}])
    );
}

#[test]
fn inline_data_becomes_image_url_data_uri() {
    let out = call(
        json!("m"),
        json!({"request": {"contents": [
            {"role": "user", "parts": [
                {"inlineData": {"mimeType": "image/png", "data": "aGk="}}
            ]}
        ]}}),
        json!(null),
    )
    .unwrap();
    // encodeDataUri(mime, data) → data:{mime};base64,{data};
    // a lone non-text part stays an array (collapseTextParts only
    // unwraps single *text* parts).
    assert_eq!(
        out["messages"][0]["content"][0]["image_url"]["url"],
        json!("data:image/png;base64,aGk=")
    );
}
