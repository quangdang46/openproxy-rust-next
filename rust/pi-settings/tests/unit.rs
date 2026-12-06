//! Expectations from `route.js:41` (pi uses `baseUrl`).

use pi_settings::has_9_router_config;
use serde_json::json;

#[test]
fn provider_detection() {
    assert!(has_9_router_config(&json!({"providers": {"9router": {"baseUrl": "http://localhost:20128"}}})));
    assert!(has_9_router_config(&json!({"providers": {"mine": {"baseUrl": "http://localhost:20128"}}})));
    assert!(!has_9_router_config(&json!({"providers": {"mine": {"baseUrl": "https://api.openai.com"}}})));
    assert!(!has_9_router_config(&json!({})));
}
