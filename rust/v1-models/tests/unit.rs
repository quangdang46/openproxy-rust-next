//! Expectations from `route.js:172,195,203,270,280`.

use serde_json::json;
use v1_models::{combo_matches_kinds, infer_kind_from_unknown_model_id, model_kind, parse_openai_style_models, provider_matches_kinds};

#[test]
fn parse_models_shapes() {
    assert_eq!(parse_openai_style_models(&json!([1, 2])), json!([1, 2]));
    assert_eq!(parse_openai_style_models(&json!({"data": [1]})), json!([1]));
    assert_eq!(parse_openai_style_models(&json!({"models": [2]})), json!([2]));
    assert_eq!(parse_openai_style_models(&json!({"data": null, "results": [3]})), json!([3]));
    assert_eq!(parse_openai_style_models(&json!({})), json!([]));
    assert_eq!(parse_openai_style_models(&json!(null)), json!([]));
}

#[test]
fn kind_mapping_and_inference() {
    assert_eq!(model_kind(&json!({"type": "image"})), "image");
    assert_eq!(model_kind(&json!({"kind": "tts"})), "tts"); // kind maps through the same table
    assert_eq!(model_kind(&json!({"type": "weird"})), "llm");
    assert_eq!(model_kind(&json!({})), "llm");
    assert_eq!(infer_kind_from_unknown_model_id("text-embedding-3"), "embedding");
    assert_eq!(infer_kind_from_unknown_model_id("my-TTS-voice"), "tts");
    assert_eq!(infer_kind_from_unknown_model_id("dall-e-3"), "image");
    assert_eq!(infer_kind_from_unknown_model_id("dalle2"), "image");
    assert_eq!(infer_kind_from_unknown_model_id("gpt-5"), "llm");
}

#[test]
fn kind_filter_matching() {
    let provider = json!({"serviceKinds": ["image", "tts"]});
    assert!(provider_matches_kinds(Some(&provider), &["tts"]));
    assert!(!provider_matches_kinds(Some(&provider), &["llm"]));
    assert!(provider_matches_kinds(None, &["llm"]));
    assert!(provider_matches_kinds(Some(&json!({"serviceKinds": []})), &["llm"]));
    assert!(combo_matches_kinds(&json!({}), &["llm"]));
    assert!(combo_matches_kinds(&json!({"kind": "tts"}), &["tts", "llm"]));
    assert!(!combo_matches_kinds(&json!({"kind": "tts"}), &["llm"]));
}
