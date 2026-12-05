//! Typed unit tests for `detect_format_by_endpoint`.

use serde_json::json;
use translator_formats::{detect_format_by_endpoint, DetectedFormat};

#[test]
fn responses_endpoint_wins_first() {
    assert_eq!(
        detect_format_by_endpoint("/v1/responses", &json!({})),
        Some(DetectedFormat::OpenaiResponses)
    );
    // Even with an array `input`, responses is checked before chat.
    assert_eq!(
        detect_format_by_endpoint("/v1/responses", &json!({"input": []})),
        Some(DetectedFormat::OpenaiResponses)
    );
    // Substring match, not segment match.
    assert_eq!(
        detect_format_by_endpoint("/api/v1/responses/abc", &json!(null)),
        Some(DetectedFormat::OpenaiResponses)
    );
}

#[test]
fn messages_endpoint_is_claude() {
    assert_eq!(
        detect_format_by_endpoint("/v1/messages", &json!({})),
        Some(DetectedFormat::Claude)
    );
    assert_eq!(
        detect_format_by_endpoint("/v1/messages/count_tokens", &json!(null)),
        Some(DetectedFormat::Claude)
    );
}

#[test]
fn chat_completions_requires_array_input() {
    assert_eq!(
        detect_format_by_endpoint("/v1/chat/completions", &json!({"input": [1, 2]})),
        Some(DetectedFormat::Openai)
    );
    // Non-array / missing input → null fall-through.
    assert_eq!(
        detect_format_by_endpoint("/v1/chat/completions", &json!({"input": "x"})),
        None
    );
    assert_eq!(
        detect_format_by_endpoint("/v1/chat/completions", &json!({})),
        None
    );
    assert_eq!(
        detect_format_by_endpoint("/v1/chat/completions", &json!(null)),
        None
    );
}

#[test]
fn unmatched_paths_return_none() {
    for p in ["/v1/models", "/", "/v1/embeddings", ""] {
        assert_eq!(detect_format_by_endpoint(p, &json!({})), None, "{p}");
    }
}

#[test]
fn format_strings_match_js_values() {
    assert_eq!(DetectedFormat::Openai.as_str(), "openai");
    assert_eq!(DetectedFormat::OpenaiResponses.as_str(), "openai-responses");
    assert_eq!(DetectedFormat::Claude.as_str(), "claude");
}
