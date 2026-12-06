//! Expectations from `route.js:49-74`.

use api_cli_tools_grok_build_settings::{explicit_context_window, has_9_router_config};
use serde_json::json;

#[test]
fn has_9router_config_from_settings_object() {
    assert!(has_9_router_config(&json!({"model": {"base_url": "http://localhost:20128/v1"}})));
    assert!(!has_9_router_config(&json!({"model": {"base_url": ""}})));
    assert!(!has_9_router_config(&json!({})));
    assert!(!has_9_router_config(&json!(null)));
}

#[test]
fn explicit_context_window_branches() {
    assert_eq!(explicit_context_window(&json!(128000)), Some(128000));
    assert_eq!(explicit_context_window(&json!("64000")), Some(64000));
    assert_eq!(explicit_context_window(&json!(0)), None);
    assert_eq!(explicit_context_window(&json!(-5)), None);
    assert_eq!(explicit_context_window(&json!(null)), None);
}
