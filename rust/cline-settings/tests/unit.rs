//! Expectations from `route.js:47`.

use cline_settings::has_9_router_config;
use serde_json::json;

#[test]
fn openai_local_base_url_detected() {
    assert!(has_9_router_config(&json!({"actModeApiProvider": "openai", "openAiBaseUrl": "http://localhost:20128/v1"})));
    assert!(has_9_router_config(&json!({"planModeApiProvider": "openai", "openAiBaseUrl": "http://127.0.0.1:20128"})));
    assert!(!has_9_router_config(&json!({"actModeApiProvider": "anthropic", "openAiBaseUrl": "http://localhost:20128"})));
    assert!(!has_9_router_config(&json!({"actModeApiProvider": "openai", "openAiBaseUrl": "https://api.openai.com"})));
    assert!(!has_9_router_config(&json!(null)));
}
