//! Expectations from `route.js:8,15,27,33,47,53,58`.

use api_providers_client::{is_usage_eligible, mask_name, parse_positive_int, sanitize, sort_connections};
use serde_json::json;

#[test]
fn mask_long_token_names() {
    let long_token = format!("key-{}-end", "a".repeat(32));
    assert_eq!(mask_name(&json!(long_token)), json!("key-aaaa***"));
    assert_eq!(mask_name(&json!("short name here!")), json!("short name here!"));
    assert_eq!(mask_name(&json!(42)), json!(42));
    // >16 chars but no 32-char run stays visible.
    let spaced = "word ".repeat(6);
    assert_eq!(mask_name(&json!(spaced.trim())), json!(spaced.trim()));
}

#[test]
fn sanitize_whitelists_fields() {
    let c = json!({
        "id": "c1", "provider": "openai", "name": "My Key",
        "apiKey": "secret", "providerSpecificData": {"baseUrl": "http://x", "apiKey": "no"}
    });
    let out = sanitize(&c);
    assert_eq!(out["id"], json!("c1"));
    assert!(out.get("apiKey").is_none());
    assert_eq!(out["providerSpecificData"]["baseUrl"], json!("http://x"));
    assert!(out["providerSpecificData"].get("apiKey").is_none());
}

#[test]
fn parse_positive_int_rules() {
    assert_eq!(parse_positive_int(Some(&json!("12abc")), 1), 12);
    assert_eq!(parse_positive_int(Some(&json!(" 7 ")), 1), 7);
    assert_eq!(parse_positive_int(Some(&json!("-3")), 1), 1);
    assert_eq!(parse_positive_int(Some(&json!("0")), 9), 9);
    assert_eq!(parse_positive_int(Some(&json!("x")), 9), 9);
    assert_eq!(parse_positive_int(Some(&json!(5)), 9), 5);
    assert_eq!(parse_positive_int(None, 3), 3);
}

#[test]
fn sort_by_priority_then_provider() {
    let list = vec![
        json!({"provider": "b-prov"}),
        json!({"provider": "a-prov", "priority": 2}),
        json!({"provider": "c-prov", "priority": 1}),
    ];
    let out = sort_connections(&list, "priority", &[]);
    assert_eq!(out[0]["provider"], json!("c-prov"));
    assert_eq!(out[1]["provider"], json!("a-prov"));
    assert_eq!(out[2]["provider"], json!("b-prov"));
    // JS: indexOf miss = -1, so unlisted providers sort first.
    let by_provider = sort_connections(&list, "provider", &["c-prov", "a-prov"]);
    assert_eq!(by_provider[0]["provider"], json!("b-prov"));
    assert_eq!(by_provider[1]["provider"], json!("c-prov"));
    assert_eq!(by_provider[2]["provider"], json!("a-prov"));
}

#[test]
fn usage_eligibility() {
    let supported = &["openai", "claude"];
    let apikey = &["claude"];
    assert!(is_usage_eligible(&json!({"provider": "openai", "authType": "oauth"}), supported, apikey));
    assert!(is_usage_eligible(&json!({"provider": "claude", "authType": "apikey"}), supported, apikey));
    assert!(is_usage_eligible(&json!({"provider": "openai", "authType": "mcode-lease"}), supported, apikey));
    assert!(!is_usage_eligible(&json!({"provider": "openai", "authType": "apikey"}), supported, apikey));
    assert!(!is_usage_eligible(&json!({"provider": "other", "authType": "oauth"}), supported, apikey));
}
