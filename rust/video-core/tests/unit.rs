//! Typed domain tests for the real `video-core` API. The JS original is
//! `js/9router/open-sse/handlers/videoCore.js`; the corpus itself is
//! replayed by `tests/recorded.rs`.

use serde_json::json;
use video_core_rs::{SecretStrings, sanitize_text, video_config};

#[test]
fn registry_exposes_seven_video_configs() {
    assert_eq!(
        video_config("grok-web"),
        Some(video_core_rs::VideoConfig {
            executor_driven: true,
            ..Default::default()
        })
    );
    let openrouter = video_config("openrouter").expect("openrouter config");
    assert_eq!(
        openrouter.to_value(),
        json!({
            "baseUrl": "https://openrouter.ai/api/v1/videos",
            "headers": {
                "HTTP-Referer": "https://endpoint-proxy.local",
                "X-Title": "Endpoint Proxy"
            }
        })
    );
    assert_eq!(
        video_config("xai").and_then(|c| c.base_url).as_deref(),
        Some("https://api.x.ai/v1/videos")
    );
    assert_eq!(
        video_config("vertex").and_then(|c| c.base_url).as_deref(),
        Some("https://aiplatform.googleapis.com")
    );
    for id in ["muse-web", "veoaifree-web", "uc-web"] {
        assert!(video_config(id).is_some_and(|c| c.executor_driven && c.base_url.is_none()));
    }
    for id in ["", "XAI", "unknown", "openrouter/", "openrouter\n"] {
        assert_eq!(video_config(id), None, "provider {id:?}");
    }
}

#[test]
fn falsy_text_passes_through_unchanged() {
    let creds = SecretStrings {
        api_key: Some("abcdefgh".into()),
        ..Default::default()
    };
    for text in ["", "0", "false", "null", "undefined"] {
        assert_eq!(sanitize_text(text, &creds), text);
    }
}

#[test]
fn redacts_bearer_with_js_whitespace_and_case_insensitive_prefix() {
    let empty = SecretStrings::default();
    assert_eq!(
        sanitize_text("Authorization: Bearer abc.def-ghi_jkl", &empty),
        "Authorization: Bearer [redacted]"
    );
    assert_eq!(
        sanitize_text("bEaReR\u{00a0}\u{feff}abcdefgh tail", &empty),
        "Bearer [redacted] tail"
    );
    assert_eq!(
        sanitize_text("Bearer tok___=+-~", &empty),
        "Bearer [redacted]"
    );
}

#[test]
fn keeps_short_or_malformed_bearer_candidates() {
    let empty = SecretStrings::default();
    assert_eq!(sanitize_text("Bearer short", &empty), "Bearer short");
    assert_eq!(
        sanitize_text("Bearer \u{2003}abc", &empty),
        "Bearer \u{2003}abc"
    );
    assert_eq!(
        sanitize_text("Bearer abc\u{00e9}defgh", &empty),
        "Bearer abc\u{00e9}defgh"
    );
    assert_eq!(
        sanitize_text("XBearer abcdefgh", &empty),
        "XBearer [redacted]"
    );
}

#[test]
fn redacts_all_bearer_occurrences_and_credential_values() {
    let empty = SecretStrings::default();
    assert_eq!(
        sanitize_text("Bearer abcdefgh / bearer ZZZZ1111", &empty),
        "Bearer [redacted] / Bearer [redacted]"
    );
    let creds = SecretStrings {
        access_token: Some("access-value-123".into()),
        refresh_token: Some("refresh-value-456".into()),
        api_key: Some("apikey-value-789".into()),
    };
    assert_eq!(
        sanitize_text(
            "oops access-value-123 and refresh-value-456 / apikey-value-789",
            &creds
        ),
        "oops [redacted] and [redacted] / [redacted]"
    );
    let short = SecretStrings {
        api_key: Some("short".into()),
        ..Default::default()
    };
    assert_eq!(sanitize_text("key short stays", &short), "key short stays");
}

#[test]
fn redaction_order_matches_js_bearer_first_then_credentials() {
    // The JS original replaces the bearer match before the literal
    // credential needles; a credential containing a bearer prefix must
    // therefore be searched for in the already-redacted text.
    let creds = SecretStrings {
        access_token: Some("abcdefgh".into()),
        ..Default::default()
    };
    assert_eq!(
        sanitize_text("Bearer abcdefgh", &creds),
        "Bearer [redacted]"
    );
    assert_eq!(sanitize_text("", &creds), "");
}
