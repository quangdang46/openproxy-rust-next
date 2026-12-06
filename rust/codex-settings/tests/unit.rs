//! Expectations from `route.js:18,21,34` + config check.

use codex_settings::{delete_nested_section, has_9_router_config, parsed_to_writable, set_nested_section};
use serde_json::json;

#[test]
fn config_text_detection() {
    assert!(has_9_router_config("model_provider = \"9router\""));
    assert!(has_9_router_config("[model_providers.9router]"));
    assert!(!has_9_router_config("model_provider = \"openai\""));
}

#[test]
fn writable_and_nested_sections() {
    assert_eq!(parsed_to_writable(None), json!({}));
    assert_eq!(parsed_to_writable(Some(json!(null))), json!({}));
    let mut obj = json!({});
    set_nested_section(&mut obj, "model_providers.9router.base_url", json!("http://localhost:20128/v1"));
    assert_eq!(obj["model_providers"]["9router"]["base_url"], json!("http://localhost:20128/v1"));
    delete_nested_section(&mut obj, "model_providers.9router");
    assert_eq!(obj["model_providers"], json!({}));
}
