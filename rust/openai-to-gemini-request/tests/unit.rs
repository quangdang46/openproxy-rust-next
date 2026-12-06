//! Typed unit tests for the OpenAI → Gemini
//! request translators (`open-sse/translator/request/openai-to-gemini.js`).

use openai_to_gemini_request::{
    openai_to_antigravity_request, openai_to_gemini_cli_request, openai_to_gemini_request,
};
use serde_json::{Value, json};

type Translate =
    fn(&Value, &Value, &Value, &Value, &Value) -> Result<Value, String>;

const VARIANTS: [(&str, Translate); 3] = [
    ("openaiToGeminiRequest", openai_to_gemini_request),
    ("openaiToGeminiCLIRequest", openai_to_gemini_cli_request),
    ("openaiToAntigravityRequest", openai_to_antigravity_request),
];

#[test]
fn gemini_request_minimal_shape() {
    // Recorded ok for openaiToGeminiRequest:
    // ("gemini-2.5-pro", 5, true, null, entropy) ->
    // {"model":"gemini-2.5-pro","contents":[],"generationConfig":{},
    //  "safetySettings":[…5 OFF thresholds…]}.
    let out = openai_to_gemini_request(
        &json!("gemini-2.5-pro"),
        &json!(5),
        &json!(true),
        &json!(null),
        &json!({"now": 1767225600000_i64, "uuids": [], "rands": [], "thoughtSigs": {}}),
    )
    .unwrap();
    assert_eq!(out["model"], json!("gemini-2.5-pro"));
    assert!(out.get("contents").is_some());
    assert!(out.get("safetySettings").is_some());
}

#[test]
fn null_body_throws_for_all_variants() {
    // Recorded: body null -> "Cannot read properties of null
    // (reading 'temperature')" for all three variants.
    for (name, f) in VARIANTS {
        let out = f(
            &json!("m"),
            &json!(null),
            &json!(true),
            &json!(null),
            &json!({"now": 0}),
        );
        assert!(out.is_err(), "{name}: expected Err for null body");
    }
}
