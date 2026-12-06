//! Expectations from `route.js:15,60`.

use openclaw_settings::{has_9_router_config, resolve_agent_model};
use serde_json::json;

#[test]
fn provider_presence_and_model_resolution() {
    assert!(has_9_router_config(&json!({"models": {"providers": {"9router": {"models": []}}}})));
    assert!(!has_9_router_config(&json!({"models": {"providers": {}}})));
    assert!(!has_9_router_config(&json!(null)));
    assert_eq!(resolve_agent_model(&json!("gpt-5")), "gpt-5");
    assert_eq!(resolve_agent_model(&json!({"primary": "9router/gpt-5"})), "9router/gpt-5");
    assert_eq!(resolve_agent_model(&json!({})), "");
    assert_eq!(resolve_agent_model(&json!(42)), "");
}
