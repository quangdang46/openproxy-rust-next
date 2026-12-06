//! Expectations from `src/app/api/media-providers/tts/voices/route.js`.

use serde_json::json;
use tts_voices::{error_body, parse_query, status_for};

#[test]
fn provider_defaults_to_edge_tts() {
    // route.js:11: searchParams.get("provider") || "edge-tts"
    let (p, lang, key) = parse_query(&json!({}));
    assert_eq!(p, "edge-tts");
    assert_eq!(lang, None);
    assert_eq!(key, None);
    let (p, lang, key) = parse_query(&json!({"searchParams": {"provider": "elevenlabs", "lang": "en", "apiKey": "k1"}}));
    assert_eq!(p, "elevenlabs");
    assert_eq!(lang.as_deref(), Some("en"));
    assert_eq!(key.as_deref(), Some("k1"));
    // Empty provider is falsy too.
    let (p, _, _) = parse_query(&json!({"searchParams": {"provider": ""}}));
    assert_eq!(p, "edge-tts");
}

#[test]
fn status_reflects_error_field() {
    // route.js:13: data.error ? 400 : 200
    assert_eq!(status_for(&json!({"voices": []})), 200);
    assert_eq!(status_for(&json!({"error": "boom"})), 400);
    assert_eq!(status_for(&json!({"error": ""})), 200);
}

#[test]
fn error_body_fallback() {
    // route.js:15: err.message || "Failed to fetch voices"
    assert_eq!(error_body("boom"), json!({"error": "boom"}));
    assert_eq!(error_body(""), json!({"error": "Failed to fetch voices"}));
}
