//! Typed unit tests for provider-registry.

use serde_json::json;
use provider_registry::{resolve_provider, select_anthropic_beta, wants_thinking_summaries};

#[test]
fn wants_thinking_summaries_check() {
    assert!(wants_thinking_summaries(&json!({"thinking": {"display": "summarized"}})));
    assert!(!wants_thinking_summaries(&json!({"thinking": {"display": "full"}})));
    assert!(!wants_thinking_summaries(&json!({"thinking": null})));
    assert!(!wants_thinking_summaries(&json!("x")));
    assert!(!wants_thinking_summaries(&json!(null)));
    assert!(!wants_thinking_summaries(&json!({"thinking": {"display": "Summarized"}})));
}

#[test]
fn beta_flags_base_and_heavy() {
    let base = select_anthropic_beta(None, None);
    assert!(base.contains("claude-code-20250219"));
    assert!(base.contains("redact-thinking-2026-02-12"));
    // Summarized thinking removes redact-thinking.
    let no_redact = select_anthropic_beta(
        None,
        Some(&json!({"thinking": {"display": "summarized"}})),
    );
    assert!(!no_redact.contains("redact-thinking"));
    // claude-opus/sonnet add the heavy-agent flags.
    let opus = select_anthropic_beta(Some("claude-opus-4"), None);
    assert!(opus.contains("advanced-tool-use-2025-11-20"));
    assert!(opus.contains("effort-2025-11-24"));
    let sonnet = select_anthropic_beta(Some("claude-sonnet-4"), None);
    assert!(sonnet.contains("effort-2025-11-24"));
    // Other models / non-matching prefixes do not.
    let other = select_anthropic_beta(Some("gpt-5"), None);
    assert!(!other.contains("effort-2025-11-24"));
    // Case-sensitive: "Claude-opus" does not match.
    let caps = select_anthropic_beta(Some("Claude-opus"), None);
    assert!(!caps.contains("effort-2025-11-24"));
}

#[test]
fn resolve_provider_defaults() {
    let p = resolve_provider(&json!({}));
    assert_eq!(p["format"], json!("openai"));
    assert_eq!(p["executor"], json!("default"));
    assert_eq!(p["forceStream"], json!(false));
    assert_eq!(p["auth"]["header"], json!("Authorization"));
    assert_eq!(p["auth"]["source"], json!(["accessToken", "apiKey"]));
    assert_eq!(p["retry"]["502"]["attempts"], json!(3));
    assert_eq!(p["timeoutMs"], json!(60_000));
}

#[test]
fn resolve_provider_transport_merge() {
    let p = resolve_provider(&json!({
        "transport": {
            "baseUrl": "https://x",
            "format": "claude",
            "headers": {"X-A": "1"},
            "quirks": {"q": true},
            "retry": {"503": {"attempts": 9}}
        }
    }));
    assert_eq!(p["baseUrl"], json!("https://x"));
    assert_eq!(p["format"], json!("claude"));
    // The top-level spread replaces `headers`/`quirks`/`retry` wholesale
    // with the transport's sub-objects; the "merge over defaults" then
    // uses those post-spread values as the base (verified port
    // semantics) — so transport.retry is exactly what survives.
    assert_eq!(p["headers"], json!({"X-A": "1"}));
    assert_eq!(p["quirks"], json!({"q": true}));
    assert_eq!(p["retry"], json!({"503": {"attempts": 9}}));
    // Untouched defaults survive.
    assert_eq!(p["executor"], json!("default"));
    assert_eq!(p["passthroughModels"], json!(false));
}

#[test]
fn resolve_provider_falsy_entry() {
    for entry in [json!(null), json!(false), json!(0), json!(""), json!({"a": "b"})] {
        let p = resolve_provider(&entry);
        assert_eq!(p["format"], json!("openai"), "{entry}");
    }
    // transport: null / falsy → defaults only.
    let p = resolve_provider(&json!({"transport": null}));
    assert_eq!(p["format"], json!("openai"));
    let p = resolve_provider(&json!({"transport": {"format": ""}}));
    // "" is falsy as a *value* but spread still copies the key — JS
    // `{...transport}` copies format:"" over the default.
    assert_eq!(p["format"], json!(""));
}
