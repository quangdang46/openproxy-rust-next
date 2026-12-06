//! Expectations from `route.js:25-36`.

use serde_json::json;
use v1beta_models::add_model;

#[test]
fn add_model_dedupes_and_defaults() {
    let mut models = json!([]);
    let mut seen = Vec::new();
    add_model(&mut models, &mut seen, "models/gemini/gemini-2.5-pro", "Gemini 2.5 Pro", "gemini model", None);
    add_model(&mut models, &mut seen, "models/gemini/gemini-2.5-pro", "Dup", "Dup", None);
    add_model(&mut models, &mut seen, "models/gemini-2.5-pro", "Gemini 2.5 Pro", "gemini model", Some(vec!["generateContent".into(), "streamGenerateContent".into()]));
    let arr = models.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["supportedGenerationMethods"], json!(["generateContent"]));
    assert_eq!(arr[0]["inputTokenLimit"], json!(128000));
    assert_eq!(arr[0]["outputTokenLimit"], json!(8192));
    assert_eq!(arr[1]["supportedGenerationMethods"], json!(["generateContent", "streamGenerateContent"]));
}
