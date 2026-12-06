//! Typed unit tests for open-sse-config.

use open_sse_config::*;
use serde_json::{Value, json};

#[test]
fn platform_and_ua_helpers() {
    // getPlatformEnum returns a platform ordinal (number); UA is a non-empty string.
    let pe = get_platform_enum().unwrap();
    assert!(pe.is_number(), "{pe}");
    assert!(get_platform_user_agent().unwrap().is_string());
    let ua = gemini_cli_user_agent(None).unwrap();
    assert!(ua.as_str().unwrap().contains("GeminiCLI"), "{ua}");
    let ua = gemini_cli_user_agent(Some("gemini-2.5-pro".to_string())).unwrap();
    assert!(ua.as_str().unwrap().contains("GeminiCLI"), "{ua}");
}

#[test]
fn kiro_model_helpers() {
    assert!(is_agentic_model("claude-x-agentic".to_string()).unwrap());
    assert!(!is_agentic_model("claude-x".to_string()).unwrap());
    assert_eq!(
        strip_agentic_suffix("claude-x-agentic".to_string()).unwrap(),
        "claude-x"
    );
    assert!(is_thinking_model("claude-x-thinking".to_string()).unwrap());
    assert_eq!(
        strip_thinking_suffix("claude-x-thinking".to_string()).unwrap(),
        "claude-x"
    );
    assert_eq!(
        normalize_kiro_upstream_model_id("CLAUDE-3-7-SONNET-20250219".to_string()).unwrap(),
        "claude-sonnet-4.5"
    );
    assert!(resolve_kiro_model("some-model".to_string()).is_ok());
}

#[test]
fn kiro_effort_paths() {
    // Corpus exercises only the null path; unrecognized models → null.
    assert!(resolve_kiro_effort_path(json!("gpt-5")).unwrap().is_null());
    assert!(resolve_kiro_effort_path(json!("unknown-model")).unwrap().is_null());
    assert!(uses_kiro_native_gpt_effort(json!({}), json!("gpt-5")).is_ok());
    assert!(supports_kiro_additional_model_request_fields(json!("gpt-5")).is_ok());
}

#[test]
fn retry_and_misc() {
    let e = resolve_retry_entry(Value::Null).unwrap();
    assert_eq!(e, json!({"attempts": 0, "delayMs": 2000}));
    let e = resolve_retry_entry(json!({"attempts": 3, "delayMs": 500})).unwrap();
    assert_eq!(e, json!({"attempts": 3, "delayMs": 500}));
    assert!(build_tts_provider_models().is_ok());
    assert!(get_model_info(json!("x")).is_ok());
    assert!(resolve_ollama_local_host(json!({})).is_ok());
    assert!(resolve_xiaomi_tokenplan_base_url(json!({})).is_ok());
}
