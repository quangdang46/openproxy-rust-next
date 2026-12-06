//! Expectations from `dashboardGuard.js:105,141,145,195`.

use dashboard_guard::{extract_api_key, is_loopback_hostname, is_public_api, is_public_llm_api};
use serde_json::json;

#[test]
fn loopback_forms() {
    assert!(is_loopback_hostname(Some("localhost")));
    assert!(is_loopback_hostname(Some("LOCALHOST:20128")));
    assert!(is_loopback_hostname(Some("[::1]:20128")));
    assert!(is_loopback_hostname(Some("::1")));
    assert!(is_loopback_hostname(Some("::ffff:127.0.0.1")));
    assert!(is_loopback_hostname(Some("127.0.0.1:8080")));
    assert!(!is_loopback_hostname(Some("example.com")));
    assert!(!is_loopback_hostname(Some("127.0.0.1:80:90")));
    assert!(!is_loopback_hostname(Some("[::1")));
    assert!(!is_loopback_hostname(None));
}

#[test]
fn public_paths() {
    assert!(is_public_llm_api("/v1/chat/completions"));
    assert!(is_public_llm_api("/v1beta"));
    assert!(!is_public_llm_api("/v1x"));
    assert!(is_public_api("/api/health"));
    assert!(is_public_api("/api/auth/login/callback"));
    assert!(!is_public_api("/api/keys"));
}

#[test]
fn api_key_extraction_order() {
    let h = |pairs: serde_json::Value| pairs;
    assert_eq!(
        extract_api_key(&h(json!([["authorization", "Bearer sk-1"], ["x-api-key", "sk-2"]])), &json!({})),
        Some("sk-1".to_string())
    );
    assert_eq!(
        extract_api_key(&h(json!([["X-Api-Key", "sk-2"]])), &json!({"key": "sk-3"})),
        Some("sk-2".to_string())
    );
    assert_eq!(
        extract_api_key(&h(json!([])), &json!({"key": "sk-3"})),
        Some("sk-3".to_string())
    );
    assert_eq!(extract_api_key(&h(json!([])), &json!({})), None);
}
