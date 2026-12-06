//! Expectations from `src/app/api/v1beta/models/[...path]/route.js`.

use serde_json::json;
use v1beta_models_path::{finish_reason, gemini_response, is_valid_native_model, normalize_native_model, parse_path};

#[test]
fn path_parsing() {
    // route.js:64-84
    let (model, action, stream) = parse_path(&["gemini".into(), "gemini-2.5-pro:generateContent".into()]);
    assert_eq!(model, "gemini/gemini-2.5-pro");
    assert_eq!(action, ":generateContent");
    assert!(!stream);
    let (model, action, stream) = parse_path(&["gemini-2.5-pro:streamGenerateContent".into()]);
    assert_eq!(model, "gemini-2.5-pro");
    assert_eq!(action, ":streamGenerateContent");
    assert!(stream);
}

#[test]
fn native_model_rules() {
    // route.js:17 pattern, 138-142 normalization
    assert!(is_valid_native_model("gemini-2.5-pro_1.x:y"));
    assert!(!is_valid_native_model("bad/model"));
    assert!(!is_valid_native_model(""));
    assert_eq!(normalize_native_model("models/gemini-pro"), "gemini-pro");
    assert_eq!(normalize_native_model("gemini/gemini-pro"), "gemini-pro");
    assert_eq!(normalize_native_model("models/gemini/gemini-pro"), "gemini-pro");
}

#[test]
fn finish_reason_map() {
    // route.js:413-418, default STOP (route.js:487,563)
    assert_eq!(finish_reason(Some("stop")), "STOP");
    assert_eq!(finish_reason(Some("length")), "MAX_TOKENS");
    assert_eq!(finish_reason(Some("content_filter")), "SAFETY");
    assert_eq!(finish_reason(Some("tool_calls")), "STOP");
    assert_eq!(finish_reason(Some("other")), "STOP");
    assert_eq!(finish_reason(None), "STOP");
}

#[test]
fn gemini_response_shaping() {
    // route.js:548-586
    let body = json!({
        "model": "gemini-2.5-pro",
        "choices": [{"message": {"content": "Hello", "reasoning_content": "thinking"}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 3, "completion_tokens": 5, "total_tokens": 8,
                  "completion_tokens_details": {"reasoning_tokens": 2}}
    });
    let out = gemini_response(&body, "fallback-model");
    assert_eq!(out["candidates"][0]["finishReason"], json!("STOP"));
    assert_eq!(out["candidates"][0]["content"]["parts"][0]["thought"], json!(true));
    assert_eq!(out["candidates"][0]["content"]["parts"][1]["text"], json!("Hello"));
    assert_eq!(out["modelVersion"], json!("gemini-2.5-pro"));
    assert_eq!(out["usageMetadata"]["promptTokenCount"], json!(3));
    assert_eq!(out["usageMetadata"]["thoughtsTokenCount"], json!(2));
}
