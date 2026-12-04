//! Hand-written tests for the typed adapter API.

use chatgpt_web_adapter::{
    chat_gpt_web_storage_state_from_cookie_header, normalize_chat_gpt_web_storage_state,
    plugin_hints, prepare_chat_gpt_web_browser_request, read_storage_state,
};
use serde_json::{Value, json};

#[test]
fn plugin_hints_filters_and_dedups() {
    let hints = vec![
        "plugin:search".to_string(),
        "plugin:bad hint!".to_string(), // space -> rejected
        "plugin:search".to_string(),    // duplicate -> dropped
        "plugin:code_exec-2".to_string(),
        "not-a-plugin".to_string(),
        "plugin:".to_string(), // empty suffix -> rejected
    ];
    assert_eq!(
        plugin_hints(&hints),
        vec!["plugin:search".to_string(), "plugin:code_exec-2".to_string()]
    );
    assert!(plugin_hints(&[]).is_empty());
}

#[test]
fn cookie_header_to_storage_state() {
    // Bare session token -> __Secure-next-auth.session-token cookie.
    let state = chat_gpt_web_storage_state_from_cookie_header("tok123").unwrap();
    let cookies = state["cookies"].as_array().unwrap();
    assert_eq!(cookies.len(), 1);
    assert_eq!(cookies[0]["name"], "__Secure-next-auth.session-token");
    assert_eq!(cookies[0]["value"], "tok123");

    // `Cookie:` prefix + k=v pairs — the session-token cookie is
    // required by the JS original.
    let state = chat_gpt_web_storage_state_from_cookie_header(
        "Cookie: __Secure-next-auth.session-token=tok; a=1; b=2",
    )
    .unwrap();
    let cookies = state["cookies"].as_array().unwrap();
    assert_eq!(cookies.len(), 3);
    // Missing the required cookie -> JS error.
    let err = chat_gpt_web_storage_state_from_cookie_header("Cookie: a=1")
        .unwrap_err();
    assert_eq!(
        err,
        "ChatGPT Web Cookie header is missing __Secure-next-auth.session-token"
    );

    // Empty -> JS error text.
    let err = chat_gpt_web_storage_state_from_cookie_header("   ").unwrap_err();
    assert_eq!(err, "ChatGPT Web Cookie header is empty");
}

#[test]
fn normalize_rejects_bad_state() {
    let err = normalize_chat_gpt_web_storage_state(&json!({"cookies": []})).unwrap_err();
    assert!(!err.is_empty());
    // Valid minimal state passes through.
    let ok = normalize_chat_gpt_web_storage_state(&json!({
        "cookies": [], "origins": []
    }))
    .unwrap();
    assert_eq!(ok["cookies"], json!([]));
}

#[test]
fn prepare_requires_object_body() {
    let err = prepare_chat_gpt_web_browser_request(&Value::Null, &json!(null)).unwrap_err();
    assert_eq!(
        err,
        "ChatGPT Web clean-room adapter requires an object body"
    );
    // Object body without messages -> the messages error.
    let err = prepare_chat_gpt_web_browser_request(&Value::Null, &json!({"a": "b"}))
        .unwrap_err();
    assert_eq!(err, "ChatGPT Web clean-room adapter requires messages");
}

#[test]
fn read_storage_state_prefers_provider_data() {
    // No usable storageState/apiKey -> invalid-state error.
    let err = read_storage_state(&json!({})).unwrap_err();
    assert_eq!(err, "ChatGPT Web browser storage state is invalid");
    // apiKey as a bare session token -> cookie-header path.
    let state = read_storage_state(&json!({"apiKey": "tok"})).unwrap();
    assert_eq!(state["cookies"][0]["name"], "__Secure-next-auth.session-token");
}
