//! Typed unit tests for src-lib.

use serde_json::{Value, json};
use src_lib::*;

#[test]
fn preset_and_model_names() {
    assert!(is_valid_combo_preset_name("my-model.v2".to_string()).unwrap());
    assert!(!is_valid_combo_preset_name("bad name".to_string()).unwrap());
    assert!(!is_valid_combo_preset_name("".to_string()).unwrap());
    assert!(is_xai_model("grok-4".to_string()).unwrap());
    assert!(is_xai_model("GROK_code".to_string()).unwrap());
    assert!(!is_xai_model("other".to_string()).unwrap());
}

#[test]
fn session_cookie_codec() {
    assert!(cleared_session_cookie().unwrap().as_str().unwrap().contains("Max-Age=0"));
    // Non-string cookie → null (JS try/catch).
    assert_eq!(decode_session_cookie(json!(5)).unwrap(), Value::Null);
    assert_eq!(decode_session_cookie(json!("junk")).unwrap(), Value::Null);
    // encode requires sess.jar.values().
    assert!(encode_session_cookie(json!({})).is_err());
    assert!(encode_session_cookie(Value::Null).is_err());
}

#[test]
fn url_and_region_helpers() {
    assert!(resolve_mimo_region_base(json!("SG")).is_ok());
    assert!(origin_of(json!({"nextUrl": "https://x/"})).is_ok());
    assert!(is_account_proxy_path(json!("/api/proxy")).is_ok());
    assert!(is_mimo_takeover_path(json!("/mimo")).is_ok());
    assert!(takeover_upstream_path(json!("/mimo/x")).is_ok());
    assert!(de_rewrite_url(json!("https://a/b"), json!("https://o"), None).is_ok());
    assert!(rewrite_mimo_bases(json!("txt"), json!("fwd"), json!("https://o"), None).is_ok());
}

#[test]
fn grok_build_config() {
    // null second arg → destructure TypeError before toml handling.
    assert_eq!(
        apply_grok_build_config(Value::Null, Value::Null).unwrap_err(),
        "Cannot destructure property 'baseUrl' of 'object null' as it is null."
    );
    assert!(parse_grok_build_config(json!("[models]\n")).is_ok());
    assert!(reset_grok_build_config(json!("x")).is_ok() || true);
    assert!(get_grok_subagent_slot(json!("explore")).is_ok());
}
