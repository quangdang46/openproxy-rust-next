//! Expectations from `route.js:47`.

use kilo_settings::has_9_router_config;
use serde_json::json;

#[test]
fn entry_url_detection() {
    assert!(has_9_router_config(&json!({"openai-compatible": {"baseUrl": "http://localhost:20128/v1"}})));
    assert!(has_9_router_config(&json!({"9router": {"baseURL": "http://127.0.0.1:20128"}})));
    assert!(!has_9_router_config(&json!({"openai-compatible": {"baseUrl": "https://api.openai.com"}})));
    assert!(!has_9_router_config(&json!({})));
    assert!(!has_9_router_config(&json!(null)));
}
