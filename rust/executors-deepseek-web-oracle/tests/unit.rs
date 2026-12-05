//! Typed tests for the real DeepSeek oracle API.

use executors_deepseek_web_oracle::{
    DeepSeekError, ModelOptions, ModelType, parse_deep_seek_error_payload, resolve_model_options,
};
use serde_json::json;

#[test]
fn model_family_and_flags_from_name() {
    let o = resolve_model_options("deepseek-r1", &json!({}));
    assert_eq!(o, ModelOptions {
        model_type: ModelType::Default,
        thinking_enabled: true,
        search_enabled: false,
    });
    let o = resolve_model_options("DeepSeek-V3-Pro", &json!({}));
    assert_eq!(o.model_type, ModelType::Expert);
    let o = resolve_model_options("model", &json!({"search": true}));
    assert!(o.search_enabled);
    assert!(!o.thinking_enabled);
}

#[test]
fn strict_true_flags_and_truthy_reasoning_effort() {
    let o = resolve_model_options("model", &json!({"thinking": true, "reasoning_effort": "high"}));
    assert!(o.thinking_enabled);
    let o = resolve_model_options("model", &json!({"web_search": true, "search": 1}));
    assert!(o.search_enabled);
    let o = resolve_model_options("model", &json!({"thinking": 1}));
    assert!(!o.thinking_enabled);
}

#[test]
fn error_payload_prefers_msg_then_biz_msg() {
    let e = parse_deep_seek_error_payload(&json!({"code": 429, "msg": "rate limit"}));
    assert_eq!(e, Some(DeepSeekError {
        code: 429.0,
        message: "rate limit".into(),
    }));
    let e = parse_deep_seek_error_payload(&json!({
        "code": 500,
        "data": {"biz_msg": "upstream"}
    }));
    assert_eq!(e.unwrap().message, "upstream");
}

#[test]
fn zero_code_and_non_object_payloads_are_null() {
    assert_eq!(parse_deep_seek_error_payload(&json!({"code": 0})), None);
    assert_eq!(parse_deep_seek_error_payload(&json!(null)), None);
    assert_eq!(parse_deep_seek_error_payload(&json!("error")), None);
    assert_eq!(parse_deep_seek_error_payload(&json!({"msg": "x"})), None);
}
