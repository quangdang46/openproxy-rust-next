//! Expectations from `route.js:15,104` + `coworkPlugins.js:5-13`.

use claude_settings::{build_exa_mcp_entry, has_9_router};
use serde_json::json;

#[test]
fn exa_entry_shape() {
    assert_eq!(build_exa_mcp_entry(), json!({"type": "http", "url": "https://mcp.exa.ai/mcp"}));
}

#[test]
fn env_base_url_detection() {
    assert!(has_9_router(&json!({"env": {"ANTHROPIC_BASE_URL": "http://localhost:20128"}})));
    assert!(!has_9_router(&json!({"env": {}})));
    assert!(!has_9_router(&json!({"env": {"ANTHROPIC_BASE_URL": ""}})));
    assert!(!has_9_router(&json!(null)));
}
