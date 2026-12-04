//! Typed unit tests for the `open-sse/services/provider.js` port.

use providerutils_rs::{
    ApiType, detect_format, get_target_format, has_thinking_config,
    is_last_message_from_user, normalize_thinking_config,
    resolve_openai_compatible_api_type, resolve_transport,
};
use serde_json::json;

#[test]
fn api_type_prefers_stored_value() {
    let creds = json!({"providerSpecificData": {"apiType": "responses"}});
    assert_eq!(
        resolve_openai_compatible_api_type(&json!("openai-compatible-x"), &creds).unwrap(),
        ApiType::Responses
    );
    // Stored value wins even when the id suggests chat.
    let creds = json!({"providerSpecificData": {"apiType": "chat"}});
    assert_eq!(
        resolve_openai_compatible_api_type(&json!("openai-compatible-responses-x"), &creds).unwrap(),
        ApiType::Chat
    );
    // Non-"chat"/"responses" stored values are ignored.
    let creds = json!({"providerSpecificData": {"apiType": "weird"}});
    assert_eq!(
        resolve_openai_compatible_api_type(&json!("openai-compatible-responses-x"), &creds).unwrap(),
        ApiType::Responses
    );
}

#[test]
fn api_type_provider_substring_fallback() {
    assert_eq!(
        resolve_openai_compatible_api_type(&json!("openai-compatible-responses-abc"), &json!({})).unwrap(),
        ApiType::Responses
    );
    assert_eq!(
        resolve_openai_compatible_api_type(&json!("openai-compatible-chat-abc"), &json!({})).unwrap(),
        ApiType::Chat
    );
    // Non-string provider → no substring check.
    assert_eq!(
        resolve_openai_compatible_api_type(&json!(42), &json!({})).unwrap(),
        ApiType::Chat
    );
}

#[test]
fn detect_format_openai_responses() {
    // input array/string without messages → openai-responses.
    assert_eq!(
        detect_format(&json!({"input": [{"role": "user"}]})).unwrap(),
        "openai-responses"
    );
    assert_eq!(detect_format(&json!({"input": "hi"})).unwrap(), "openai-responses");
    // messages present → falls through.
    assert_eq!(
        detect_format(&json!({"input": [], "messages": []})).unwrap(),
        "openai"
    );
}

#[test]
fn detect_format_antigravity_and_gemini() {
    assert_eq!(
        detect_format(&json!({"request": {"contents": []}, "userAgent": "antigravity"})).unwrap(),
        "antigravity"
    );
    assert_eq!(
        detect_format(&json!({"request": {"contents": []}, "userAgent": "other"})).unwrap(),
        "openai"
    );
    assert_eq!(detect_format(&json!({"contents": []})).unwrap(), "gemini");
    // Falsy contents → not gemini.
    assert_eq!(detect_format(&json!({"contents": null})).unwrap(), "openai");
}

#[test]
fn detect_format_claude_blocks() {
    // system + first content block type text, no model slash → claude.
    assert_eq!(
        detect_format(&json!({
            "messages": [{"role": "user", "content": [{"type": "text", "text": "hi"}]}],
            "system": "sys"
        }))
        .unwrap(),
        "claude"
    );
    // Same content but model contains "/" → the content-block
    // sub-checks are skipped; `system` defined still yields claude via
    // the outer `body.system !== undefined` check.
    assert_eq!(
        detect_format(&json!({
            "model": "vendor/claude",
            "messages": [{"role": "user", "content": [{"type": "text", "text": "hi"}]}],
            "system": "sys"
        }))
        .unwrap(),
        "claude"
    );
    // …but without system/anthropic_version the slash gate keeps a
    // tool_use block from classifying as claude.
    assert_eq!(
        detect_format(&json!({
            "model": "vendor/claude",
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "hi"},
                {"type": "tool_use", "id": "t"}
            ]}]
        }))
        .unwrap(),
        "openai"
    );
    // Claude image block → claude even without system.
    assert_eq!(
        detect_format(&json!({
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "hi"},
                {"type": "image", "source": {"type": "base64"}}
            ]}]
        }))
        .unwrap(),
        "claude"
    );
    // OpenAI image_url → openai.
    assert_eq!(
        detect_format(&json!({
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "hi"},
                {"type": "image_url", "image_url": {"url": "https://x"}}
            ]}]
        }))
        .unwrap(),
        "openai"
    );
    // tool_use (after a leading text block — the gate reads
    // content[0].type) → claude.
    assert_eq!(
        detect_format(&json!({
            "messages": [{"role": "user", "content": [
                {"type": "text", "text": "hi"},
                {"type": "tool_use", "id": "t"}
            ]}]
        }))
        .unwrap(),
        "claude"
    );
}

#[test]
fn detect_format_null_body_throws() {
    let err = detect_format(&json!(null)).unwrap_err();
    assert_eq!(err, "TypeError: Cannot read properties of null (reading 'input')");
}

#[test]
fn is_last_message_from_user_cases() {
    // No messages → true.
    assert!(is_last_message_from_user(&json!({})).unwrap());
    // Empty array → length falsy → true.
    assert!(is_last_message_from_user(&json!({"messages": []})).unwrap());
    // Last role user → true; assistant → false.
    assert!(
        is_last_message_from_user(&json!({"messages": [{"role": "user"}]})).unwrap()
    );
    assert!(
        !is_last_message_from_user(&json!({
            "messages": [{"role": "user"}, {"role": "assistant"}]
        }))
        .unwrap()
    );
    // contents fallback when messages falsy.
    assert!(
        is_last_message_from_user(&json!({"messages": null, "contents": [{"role": "user"}]})).unwrap()
    );
    // String messages: length is UTF-16 units; index → char (no role) → false.
    assert!(!is_last_message_from_user(&json!({"messages": "ab"})).unwrap());
    // null body → TypeError.
    assert!(is_last_message_from_user(&json!(null)).is_err());
}

#[test]
fn thinking_config_detection() {
    assert!(!has_thinking_config(&json!({})).unwrap());
    assert!(has_thinking_config(&json!({"reasoning_effort": "high"})).unwrap());
    assert!(has_thinking_config(&json!({"reasoning_effort": ""})).unwrap() == false);
    assert!(has_thinking_config(&json!({"thinking": {"type": "enabled"}})).unwrap());
    assert!(!has_thinking_config(&json!({"thinking": {"type": "disabled"}})).unwrap());
    assert!(has_thinking_config(&json!(null)).is_err());
}

#[test]
fn normalize_thinking_config_deletes_when_not_user_or_tool() {
    // Last message assistant → delete thinking.
    let body = json!({
        "thinking": {"type": "enabled"},
        "messages": [{"role": "user"}, {"role": "assistant"}],
        "other": 1
    });
    let out = normalize_thinking_config(&body).unwrap();
    assert!(out.get("thinking").is_none());
    assert_eq!(out["other"], 1);
    // Key order preserved for remaining keys.
    let keys: Vec<&str> = out.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["messages", "other"]);

    // Last message user → thinking kept.
    let body = json!({
        "thinking": {"type": "enabled"},
        "messages": [{"role": "assistant"}, {"role": "user"}]
    });
    let out = normalize_thinking_config(&body).unwrap();
    assert!(out.get("thinking").is_some());

    // Last message tool → thinking kept.
    let body = json!({
        "thinking": {"type": "enabled"},
        "messages": [{"role": "assistant"}, {"role": "tool", "tool_call_id": "x"}]
    });
    let out = normalize_thinking_config(&body).unwrap();
    assert!(out.get("thinking").is_some());

    // No thinking member → unchanged.
    let body = json!({"messages": [{"role": "assistant"}]});
    let out = normalize_thinking_config(&body).unwrap();
    assert_eq!(out, body);
}

#[test]
fn target_format_compat_prefixes() {
    assert_eq!(
        get_target_format(&json!("openai-compatible-responses-x"), &json!({})).unwrap(),
        "openai-responses"
    );
    assert_eq!(
        get_target_format(&json!("openai-compatible-chat-x"), &json!({})).unwrap(),
        "openai"
    );
    assert_eq!(
        get_target_format(&json!("anthropic-compatible-x"), &json!({})).unwrap(),
        "claude"
    );
    // Unknown provider → PROVIDERS.openai fallback → "openai".
    assert_eq!(get_target_format(&json!("no-such-provider"), &json!({})).unwrap(), "openai");
    // Registry provider with a format.
    let out = get_target_format(&json!("claude"), &json!({})).unwrap();
    assert!(!out.is_empty());
}

#[test]
fn resolve_transport_match() {
    // Find a provider with transports in the embedded registry; if none,
    // unknown provider → None.
    assert_eq!(
        resolve_transport(&json!("definitely-not-a-provider"), &json!("openai")).unwrap(),
        None
    );
}
