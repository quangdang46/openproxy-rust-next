//! Typed unit tests for tts-providers.

use serde_json::json;
use tts_providers::{
    get_tts_adapter, gemini_voices, parse_model_voice, ModelVoice, TtsAdapter,
};

#[test]
fn adapter_lookup() {
    assert_eq!(get_tts_adapter("gemini"), Some(TtsAdapter::Gemini));
    assert_eq!(get_tts_adapter("google-tts"), Some(TtsAdapter::GoogleTts));
    assert!(TtsAdapter::GoogleTts.no_auth());
    assert!(TtsAdapter::EdgeTts.no_auth());
    assert!(TtsAdapter::LocalDevice.no_auth());
    assert!(!TtsAdapter::Gemini.no_auth());
    assert_eq!(TtsAdapter::Gemini.key(), "gemini");
    for p in ["GEMINI", "gemini ", "toString", "__proto__", "", "x"] {
        assert_eq!(get_tts_adapter(p), None, "{p}");
    }
}

#[test]
fn gemini_voices_table() {
    let v = gemini_voices();
    assert_eq!(v.len(), 30);
    assert_eq!(v[0].voice_id, "Zephyr");
    assert_eq!(v[0].language, "en");
    assert_eq!(v[0].gender, "Female");
    assert!(v.iter().all(|x| x.voice_id == x.name));
}

#[test]
fn parse_model_voice_paths() {
    // Empty model → verbatim defaults.
    assert_eq!(
        parse_model_voice("", Some("dm"), Some("dv"), &[]),
        ModelVoice { model_id: "dm".into(), voice_id: "dv".into() }
    );
    assert_eq!(
        parse_model_voice("", None, None, &[]),
        ModelVoice { model_id: "".into(), voice_id: "".into() }
    );

    // Exact known-model match → default voice verbatim.
    assert_eq!(
        parse_model_voice("gemini", None, Some("Aoede"), &["gemini", "openai"]),
        ModelVoice { model_id: "gemini".into(), voice_id: "Aoede".into() }
    );

    // Prefix match "{id}/…" → voice is the suffix.
    assert_eq!(
        parse_model_voice("gemini/Zephyr", None, None, &["gemini"]),
        ModelVoice { model_id: "gemini".into(), voice_id: "Zephyr".into() }
    );

    // Longest known id wins (sorted desc by length).
    assert_eq!(
        parse_model_voice("abc-def/x", None, None, &["abc", "abc-def"]),
        ModelVoice { model_id: "abc-def".into(), voice_id: "x".into() }
    );

    // lastIndexOf("/") split at i > 0.
    assert_eq!(
        parse_model_voice("openai/gpt-4o", None, None, &[]),
        ModelVoice { model_id: "openai".into(), voice_id: "gpt-4o".into() }
    );
    // i == 0 → no split → fallback.
    assert_eq!(
        parse_model_voice("/x", None, None, &[]),
        ModelVoice { model_id: "/x".into(), voice_id: "/x".into() }
    );
    // Trailing slash: i>0 → modelId before, voiceId "".
    assert_eq!(
        parse_model_voice("a/", None, None, &[]),
        ModelVoice { model_id: "a".into(), voice_id: "".into() }
    );

    // Fallback: `default || model` — empty default is falsy.
    assert_eq!(
        parse_model_voice("m", Some(""), Some("dv"), &[]),
        ModelVoice { model_id: "m".into(), voice_id: "dv".into() }
    );
    assert_eq!(
        parse_model_voice("m", Some("dm"), None, &[]),
        ModelVoice { model_id: "dm".into(), voice_id: "m".into() }
    );
}

#[test]
fn utf16_slicing_with_astral_chars() {
    // "𝄞" is 2 UTF-16 units; slice indices are unit-based.
    let r = parse_model_voice("id/𝄞x", None, None, &["id"]);
    assert_eq!(r.model_id, "id");
    assert_eq!(r.voice_id, "𝄞x");
}
