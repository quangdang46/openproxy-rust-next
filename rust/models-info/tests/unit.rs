//! Expectations from `route.js:6,16,18`.

use models_info::{build_info, kind_endpoint};
use serde_json::json;

#[test]
fn kind_endpoints() {
    assert_eq!(kind_endpoint("llm"), Some("/v1/chat/completions"));
    assert_eq!(kind_endpoint("imageToText"), Some("/v1/chat/completions"));
    assert_eq!(kind_endpoint("webFetch"), Some("/v1/fetch"));
    assert_eq!(kind_endpoint("bogus"), None);
}

#[test]
fn build_info_copies_truthy_fields() {
    let model = json!({"id": "gpt-5", "name": "GPT-5", "contextWindow": 400000, "capabilities": null});
    let out = build_info("openai", "openai", &model, "llm", None);
    assert_eq!(out["id"], json!("openai/gpt-5"));
    assert_eq!(out["name"], json!("GPT-5"));
    assert_eq!(out["owned_by"], json!("openai"));
    assert_eq!(out["contextWindow"], json!(400000));
    assert!(out.get("capabilities").is_none());
    assert_eq!(out["endpoint"], json!("/v1/chat/completions"));
}

#[test]
fn tts_voices_url_and_search_fields() {
    let tts = build_info("el", "elevenlabs", &json!({"id": "voice-1"}), "tts", None);
    assert_eq!(tts["voicesUrl"], json!("/v1/audio/voices?provider=elevenlabs"));
    let plain = build_info("oai", "openai", &json!({"id": "tts-1"}), "tts", None);
    assert!(plain.get("voicesUrl").is_none());
    let info = json!({"searchConfig": {"searchTypes": ["web"], "maxMaxResults": 5, "requiredOptions": ["query"]}});
    let ws = build_info("ex", "exa", &json!({"id": "search"}), "webSearch", Some(&info));
    assert_eq!(ws["searchTypes"], json!(["web"]));
    assert_eq!(ws["maxResults"], json!(5));
    assert_eq!(ws["required"], json!(["query"]));
}
