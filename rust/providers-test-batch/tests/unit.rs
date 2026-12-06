//! Expectations from `route.js:12,35` + `providers.js:88-89`.

use providers_test_batch::{get_auth_group, is_compatible_provider};
use serde_json::json;

#[test]
fn compatible_prefixes() {
    assert!(is_compatible_provider(&json!("openai-compatible-foo")));
    assert!(is_compatible_provider(&json!("anthropic-compatible-bar")));
    assert!(!is_compatible_provider(&json!("openai")));
    assert!(!is_compatible_provider(&json!(null)));
}

#[test]
fn auth_group_precedence() {
    let free = &["deepseek"];
    let oauth = &["claude"];
    let apikey = &["openai"];
    // Connection authType wins.
    assert_eq!(get_auth_group(&json!("deepseek"), Some(&json!({"authType": "apikey"})), free, oauth, apikey), "apikey");
    assert_eq!(get_auth_group(&json!("deepseek"), Some(&json!({"authType": "oauth"})), free, oauth, apikey), "free");
    assert_eq!(get_auth_group(&json!("claude"), Some(&json!({"authType": "oauth"})), free, oauth, apikey), "oauth");
    // Table fallback.
    assert_eq!(get_auth_group(&json!("deepseek"), None, free, oauth, apikey), "free");
    assert_eq!(get_auth_group(&json!("claude"), None, free, oauth, apikey), "oauth");
    assert_eq!(get_auth_group(&json!("openai"), None, free, oauth, apikey), "apikey");
    assert_eq!(get_auth_group(&json!("openai-compatible-x"), None, free, oauth, apikey), "compatible");
    assert_eq!(get_auth_group(&json!("unknown"), None, free, oauth, apikey), "apikey");
}
