//! Typed unit tests for the shared-constants helpers.

use serde_json::json;
use shared_constants::{
    get_model_kind, get_skill_blob_url, get_skill_raw_url, is_anthropic_compatible_provider,
    is_custom_embedding_provider, is_openai_compatible_provider, is_stt_transport,
    key_access_denied_message,
};

#[test]
fn stt_transport() {
    assert!(is_stt_transport("gemini-live"));
    // JS trim semantics incl. U+FEFF.
    assert!(is_stt_transport(" \u{feff}gemini-live\t"));
    assert!(!is_stt_transport("Gemini-Live"));
    assert!(!is_stt_transport("gemini-live-x"));
    assert!(!is_stt_transport(""));
}

#[test]
fn provider_prefixes() {
    assert!(is_openai_compatible_provider("openai-compatible-foo"));
    assert!(!is_openai_compatible_provider("OpenAI-compatible-foo"));
    // Bare prefix still satisfies startsWith (JS semantics).
    assert!(is_openai_compatible_provider("openai-compatible-"));
    assert!(!is_openai_compatible_provider("openai-compatible"));
    assert!(is_anthropic_compatible_provider("anthropic-compatible-x"));
    assert!(is_anthropic_compatible_provider("anthropic-compatible-"));
    assert!(is_custom_embedding_provider("custom-embedding-x"));
    assert!(is_custom_embedding_provider("custom-embedding-"));
}

#[test]
fn messages_and_urls() {
    assert_eq!(
        key_access_denied_message("gpt-4o"),
        "This API key is not allowed to use model \"gpt-4o\""
    );
    assert_eq!(
        get_skill_raw_url("web-search"),
        "https://raw.githubusercontent.com/decolua/9router/refs/heads/master/skills/web-search/SKILL.md"
    );
    assert_eq!(
        get_skill_blob_url("web-search"),
        "https://github.com/decolua/9router/blob/master/skills/web-search/SKILL.md"
    );
}

#[test]
fn model_kind() {
    // kind wins over type; falsy kind falls through to type; fallback last.
    assert_eq!(
        get_model_kind(&json!({"kind": "chat", "type": "x"}), json!(null)),
        json!("chat")
    );
    assert_eq!(
        get_model_kind(&json!({"kind": "", "type": "embed"}), json!(null)),
        json!("embed")
    );
    assert_eq!(
        get_model_kind(&json!({"kind": 0, "type": false}), json!("fb")),
        json!("fb")
    );
    assert_eq!(get_model_kind(&json!(null), json!("fb")), json!("fb"));
    assert_eq!(get_model_kind(&json!("str"), json!(7)), json!(7));
    assert_eq!(
        get_model_kind(&json!({"kind": {"nested": 1}}), json!(null)),
        json!({"nested": 1})
    );
}
