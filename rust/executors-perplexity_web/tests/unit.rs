//! Typed unit tests for the Perplexity Web executor helpers
//! (`open-sse/executors/perplexity-web.js`).

use executors_perplexity_web::{
    build_query, format_tools_hint, parse_open_ai_messages, session_key,
};
use serde_json::json;

#[test]
fn parse_messages_empty_array() {
    let out = parse_open_ai_messages(&json!([])).unwrap();
    assert_eq!(
        out,
        json!({"systemMsg": "", "history": [], "currentMsg": ""})
    );
}

#[test]
fn parse_messages_non_iterable_errors() {
    // Recorded: `messages is not iterable` for null.
    assert!(parse_open_ai_messages(&json!(null)).is_err());
}

#[test]
fn session_key_is_deterministic_hex() {
    // Recorded: sessionKey([]) === "811c9dc5".
    assert_eq!(session_key(&json!([])).unwrap(), "811c9dc5");
    assert_eq!(session_key(&json!(["a", 1])).unwrap(), "1a27d2a1");
}

#[test]
fn format_tools_hint_empty() {
    assert_eq!(format_tools_hint(&json!(null)).unwrap(), "");
    assert_eq!(format_tools_hint(&json!({})).unwrap(), "");
}

#[test]
fn build_query_follow_up_short_circuits() {
    // `if (followUpUuid) return parsed.currentMsg`
    let parsed = json!({"currentMsg": "follow up!"});
    let out = build_query(&parsed, &json!("uuid-1"), &json!({})).unwrap();
    assert_eq!(out, json!("follow up!"));
}
