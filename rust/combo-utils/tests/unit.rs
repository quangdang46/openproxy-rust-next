//! Unit tests for the typed API (plain-JSON domain).

use combo_utils_rs::{
    detect_required_capabilities, get_combo_models_from_data, is_zero_content_response,
};
use serde_json::json;

#[test]
fn detect_capabilities_plain() {
    // Trailing user turn with an image block → vision.
    let body = json!({
        "messages": [
            {"role": "user", "content": "hi"},
            {"role": "assistant", "content": "hello"},
            {"role": "user", "content": [
                {"type": "text", "text": "look"},
                {"type": "image_url", "image_url": {"url": "https://x/y.png"}}
            ]}
        ]
    });
    let caps = detect_required_capabilities(&body).unwrap();
    assert_eq!(caps, vec!["vision".to_string()]);

    // Non-object body → empty set.
    assert!(detect_required_capabilities(&json!(null)).unwrap().is_empty());
    assert!(detect_required_capabilities(&json!("x")).unwrap().is_empty());
}

#[test]
fn zero_content_openai_and_anthropic() {
    // OpenAI: empty choices → zero content.
    assert!(is_zero_content_response(&json!({"choices": []})).unwrap());
    // OpenAI: text content → not zero.
    assert!(!is_zero_content_response(&json!({
        "choices": [{"message": {"content": "hi"}}]
    }))
    .unwrap());
    // Anthropic: only whitespace text + null stop_reason → zero.
    assert!(is_zero_content_response(&json!({
        "content": [{"type": "text", "text": "   "}],
        "stop_reason": null
    }))
    .unwrap());
    // Non-object → false.
    assert!(!is_zero_content_response(&json!(42)).unwrap());
}

#[test]
fn combo_models_lookup() {
    let combos = json!({"combos": [
        {"name": "a", "models": ["m1", "m2"]},
        {"name": "b", "models": []}
    ]});
    // Match → models array.
    let out = get_combo_models_from_data(&json!("a"), &combos).unwrap().unwrap();
    assert_eq!(out, json!(["m1", "m2"]));
    // No match / empty models → None.
    assert!(get_combo_models_from_data(&json!("zzz"), &combos).unwrap().is_none());
    assert!(get_combo_models_from_data(&json!("b"), &combos).unwrap().is_none());
    // modelStr containing "/" → None (provider/model syntax).
    assert!(get_combo_models_from_data(&json!("p/m"), &combos).unwrap().is_none());
    // combosData as bare array also works.
    let arr = json!([{"name": "a", "models": ["x"]}]);
    let out = get_combo_models_from_data(&json!("a"), &arr).unwrap().unwrap();
    assert_eq!(out, json!(["x"]));
}
