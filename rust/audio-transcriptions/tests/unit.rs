//! Expectations from `stt.js:28-38`.

use audio_transcriptions::resolve_custom_model_transport;
use serde_json::json;

#[test]
fn transport_lookup_rules() {
    let models = vec![
        json!({"type": "llm", "providerAlias": "g", "id": "m1", "transport": "x"}),
        json!({"type": "stt", "providerAlias": "g", "id": "m2", "transport": "  "}),
        json!({"type": "stt", "providerAlias": "g", "id": "m1", "transport": " gemini-live "}),
    ];
    assert_eq!(resolve_custom_model_transport(&models, "g", "m1"), Some("gemini-live".to_string()));
    assert_eq!(resolve_custom_model_transport(&models, "g", "m2"), None);
    assert_eq!(resolve_custom_model_transport(&models, "other", "m1"), None);
    assert_eq!(resolve_custom_model_transport(&[], "g", "m1"), None);
}
