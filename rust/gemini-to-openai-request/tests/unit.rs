//! Typed unit tests for the Gemini → OpenAI request translator
//! (`geminiToOpenAIRequest`, `open-sse/translator/request/gemini-to-openai.js`).
//!
//! The parity backbone is `tests/recorded.rs` (279 recorded cases);
//! these tests pin the domain rules the fuzz corpus under-covers:
//! generation-config passthrough, `adjustMaxTokens` bounds, system
//! extraction, content conversion (text/inlineData/functionCall/
//! functionResponse), message assembly order, and tool conversion.

use gemini_to_openai_request::gemini_to_open_ai_request;
use serde_json::{Value, json};

fn translate(model: Value, body: Value, stream: Value) -> Value {
    gemini_to_open_ai_request(&model, &body, &stream).expect("translation should succeed")
}

#[test]
fn minimal_shape_passes_model_and_stream_through() {
    // Recorded: ("m", {}, true) -> {model:"m", messages:[], stream:true}.
    let out = translate(json!("gemini-2.5-pro"), json!({}), json!(true));
    assert_eq!(
        out,
        json!({"model": "gemini-2.5-pro", "messages": [], "stream": true})
    );
    // `stream` is any JS value, passed through verbatim.
    let out = translate(json!(["a", 1]), json!([]), json!(["a", 1]));
    assert_eq!(out["model"], json!(["a", 1]));
    assert_eq!(out["stream"], json!(["a", 1]));
}

#[test]
fn null_body_throws_generation_config_read() {
    // Recorded 24x: body null -> "Cannot read properties of null
    // (reading 'generationConfig')" — the first body read.
    let err = gemini_to_open_ai_request(&json!("m"), &json!(null), &json!(true))
        .expect_err("null body must throw");
    assert!(
        err.contains("Cannot read properties of null (reading 'generationConfig')"),
        "unexpected error: {err}"
    );
}

#[test]
fn generation_config_temperature_and_top_p_passthrough() {
    // `!== undefined` checks: null passes through, absent is omitted.
    let out = translate(
        json!("m"),
        json!({"generationConfig": {"temperature": null, "topP": 0.9}}),
        json!(false),
    );
    assert_eq!(out["temperature"], Value::Null);
    assert_eq!(out["top_p"], json!(0.9));
    assert!(out.get("max_tokens").is_none());

    let out = translate(json!("m"), json!({"generationConfig": {}}), json!(false));
    assert!(out.get("temperature").is_none());
    assert!(out.get("top_p").is_none());
}

#[test]
fn max_tokens_adjust_rules() {
    // Ceiling 64000 (default), applied when maxOutputTokens is truthy.
    let out = translate(
        json!("m"),
        json!({"generationConfig": {"maxOutputTokens": 100000}}),
        json!(true),
    );
    assert_eq!(out["max_tokens"], json!(64000));

    // Non-empty tools raise the floor to 32000.
    let out = translate(
        json!("m"),
        json!({
            "generationConfig": {"maxOutputTokens": 100},
            "tools": [{"functionDeclarations": []}]
        }),
        json!(true),
    );
    assert_eq!(out["max_tokens"], json!(32000));

    // Falsy maxOutputTokens -> no max_tokens at all.
    let out = translate(
        json!("m"),
        json!({"generationConfig": {"maxOutputTokens": 0}}),
        json!(true),
    );
    assert!(out.get("max_tokens").is_none());
}

#[test]
fn system_instruction_extraction() {
    // String form passes through; parts form joins `p.text` values.
    let out = translate(
        json!("m"),
        json!({"systemInstruction": "Be terse."}),
        json!(true),
    );
    assert_eq!(
        out["messages"],
        json!([{"role": "system", "content": "Be terse."}])
    );

    let out = translate(
        json!("m"),
        json!({"systemInstruction": {"parts": [{"text": "A"}, {}, {"text": "B"}]}}),
        json!(true),
    );
    assert_eq!(out["messages"][0]["content"], json!("AB"));

    // Empty extracted text -> no system message.
    let out = translate(
        json!("m"),
        json!({"systemInstruction": {"parts": []}}),
        json!(true),
    );
    assert_eq!(out["messages"], json!([]));
}

#[test]
fn text_content_user_and_assistant_roles() {
    let out = translate(
        json!("m"),
        json!({"contents": [
            {"role": "user", "parts": [{"text": "hi"}]},
            {"role": "model", "parts": [{"text": "hello"}]},
            {"parts": [{"text": "no role"}]}
        ]}),
        json!(true),
    );
    // Single text part collapses to its string; any role !== "user"
    // (including absent) converts to "assistant".
    assert_eq!(
        out["messages"],
        json!([
            {"role": "user", "content": "hi"},
            {"role": "assistant", "content": "hello"},
            {"role": "assistant", "content": "no role"}
        ])
    );
}

#[test]
fn multi_part_content_stays_array_and_inline_data_encodes() {
    let out = translate(
        json!("m"),
        json!({"contents": [{"role": "user", "parts": [
            {"text": "look"},
            {"inlineData": {"mimeType": "image/png", "data": "aGk="}}
        ]}]}),
        json!(true),
    );
    assert_eq!(
        out["messages"],
        json!([{"role": "user", "content": [
            {"type": "text", "text": "look"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,aGk="}}
        ]}])
    );
}

#[test]
fn function_call_and_response_pairing() {
    // `functionResponse` results precede any co-located message; the
    // deterministic `call_<name>` id pairs request and response.
    let out = translate(
        json!("m"),
        json!({"contents": [
            {"role": "model", "parts": [
                {"functionCall": {"name": "get_weather", "args": {"city": "SF"}}}
            ]},
            {"role": "user", "parts": [
                {"functionResponse": {"name": "get_weather", "response": {"result": {"temp": 70}}}},
                {"text": "thanks"}
            ]}
        ]}),
        json!(true),
    );
    assert_eq!(
        out["messages"],
        json!([
            {"role": "assistant", "tool_calls": [{
                "id": "call_get_weather",
                "type": "function",
                "function": {"name": "get_weather", "arguments": "{\"city\":\"SF\"}"}
            }]},
            {"role": "tool", "tool_call_id": "call_get_weather", "content": "{\"temp\":70}"},
            {"role": "user", "content": "thanks"}
        ])
    );
}

#[test]
fn tools_conversion_defaults() {
    let out = translate(
        json!("m"),
        json!({"tools": [{"functionDeclarations": [
            {"name": "f", "description": "does f", "parameters": {"type": "object"}},
            {"name": "g"}
        ]}, {"other": true}]}),
        json!(true),
    );
    assert_eq!(
        out["tools"],
        json!([
            {"type": "function", "function": {
                "name": "f", "description": "does f",
                "parameters": {"type": "object"}}},
            {"type": "function", "function": {
                "name": "g", "description": "",
                "parameters": {"type": "object", "properties": {}}}}
        ])
    );
    // Non-array tools are skipped silently (Array.isArray guard).
    let out = translate(json!("m"), json!({"tools": "nope"}), json!(true));
    assert!(out.get("tools").is_none());
}

#[test]
fn non_iterable_function_declarations_throws() {
    // The one unguarded iterable: a truthy non-iterable
    // `functionDeclarations` throws the V8 source-text TypeError.
    let err = gemini_to_open_ai_request(
        &json!("m"),
        &json!({"tools": [{"functionDeclarations": {"a": 1}}]}),
        &json!(true),
    )
    .expect_err("non-iterable functionDeclarations must throw");
    assert!(
        err.contains("tool.functionDeclarations is not iterable"),
        "unexpected error: {err}"
    );
}
