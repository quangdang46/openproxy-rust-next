//! Expectations from `src/app/api/v1/audio/voices/route.js`.

use audio_voices::{
    encode_uri_component, is_valid_provider, list_body, provider_api_keys, provider_error_body, provider_url,
    raw_voices, shape_voice, url_with_lang,
};
use serde_json::json;

#[test]
fn provider_urls() {
    // route.js:5-11 PROVIDER_API
    assert_eq!(provider_url("edge-tts", "https://x").as_deref(), Some("https://x/api/media-providers/tts/voices?provider=edge-tts"));
    assert_eq!(provider_url("elevenlabs", "https://x").as_deref(), Some("https://x/api/media-providers/tts/elevenlabs/voices"));
    assert_eq!(provider_url("bogus", "https://x"), None);
    assert!(is_valid_provider("deepgram"));
    assert!(!is_valid_provider("google"));
    assert_eq!(provider_api_keys(), ["elevenlabs", "deepgram", "inworld", "edge-tts", "local-device"]);
}

#[test]
fn provider_error_lists_keys() {
    // route.js:29: Object.keys(PROVIDER_API).join(", ")
    assert_eq!(
        provider_error_body()["error"]["message"],
        json!("provider must be one of: elevenlabs, deepgram, inworld, edge-tts, local-device")
    );
    assert_eq!(provider_error_body()["error"]["type"], json!("invalid_request_error"));
}

#[test]
fn lang_appending() {
    // route.js:41: baseUrl.includes("?") ? "&" : "?"
    assert_eq!(url_with_lang("https://x/v?provider=edge-tts", Some("en")), "https://x/v?provider=edge-tts&lang=en");
    assert_eq!(url_with_lang("https://x/v", Some("en")), "https://x/v?lang=en");
    assert_eq!(url_with_lang("https://x/v", None), "https://x/v");
    assert_eq!(encode_uri_component("en US"), "en%20US");
}

#[test]
fn voice_shaping() {
    // route.js:53-65
    let data = json!({"voices": [{"id": "v1", "name": "Alice", "lang": "en", "gender": "feminine"}]});
    let rows = raw_voices(&data, true);
    assert_eq!(rows.len(), 1);
    let row = shape_voice(&rows[0], "el");
    assert_eq!(row, json!({"id": "v1", "name": "Alice", "lang": "en", "gender": "feminine", "model": "el/v1"}));
    // No-lang path flattens byLang (route.js:55).
    let grouped = json!({"byLang": {"en": {"voices": [{"id": "a"}]}, "fr": {"voices": [{"id": "b"}, {"id": "c"}]}}});
    assert_eq!(raw_voices(&grouped, false).len(), 3);
    assert_eq!(list_body(vec![row])["object"], json!("list"));
}
