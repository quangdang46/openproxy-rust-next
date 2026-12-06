//! Expectations from `route.js` helpers (has9RouterConfig/build9RouterConfig).

use deepseek_tui_settings::{build_9_router_config, has_9_router_config};
use serde_json::json;

#[test]
fn local_openai_provider_detected() {
    let cfg = json!({"provider": "openai", "providers.openai": {"base_url": "http://localhost:20128/v1"}});
    assert!(has_9_router_config(&cfg));
    let remote = json!({"provider": "openai", "providers.openai": {"base_url": "https://api.deepseek.com"}});
    assert!(!has_9_router_config(&remote));
    assert!(!has_9_router_config(&json!({"provider": "deepseek"})));
}

#[test]
fn build_config_template() {
    let out = build_9_router_config("http://localhost:20128", "sk-x", "deepseek-chat");
    assert!(out.starts_with("provider = \"openai\""));
    assert!(out.contains("base_url = \"http://localhost:20128/v1\""));
    assert!(out.contains("api_key = \"sk-x\""));
    assert!(out.contains("model = \"deepseek-chat\""));
}
