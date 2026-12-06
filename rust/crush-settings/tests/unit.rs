//! Expectations from `route.js:36` (crush uses `base_url`).

use crush_settings::has_9_router_config;
use serde_json::json;

#[test]
fn provider_detection() {
    assert!(has_9_router_config(&json!({"providers": {"9router": {"base_url": "http://localhost:20128"}}})));
    assert!(has_9_router_config(&json!({"providers": {"mine": {"base_url": "http://localhost:20128"}}})));
    assert!(!has_9_router_config(&json!({"providers": {"mine": {"base_url": "https://api.openai.com"}}})));
    assert!(!has_9_router_config(&json!({})));
}
