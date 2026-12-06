//! Expectations from `route.js:11-29`, `filters.js:9-59`.

use serde_json::json;
use suggested_models::{
    apply_filter, filter_airforce_free, filter_minimax_code, filter_opencode_free,
    filter_openrouter_free, normalize_catalog_payload, validate_suggested_query,
};

#[test]
fn guard_and_filters() {
    assert!(validate_suggested_query(Some("u"), Some("mimo-free")).is_ok());
    assert_eq!(
        validate_suggested_query(None, Some("mimo-free")).unwrap_err(),
        json!({"error": "Missing url or type", "status": 400})
    );
    assert_eq!(
        validate_suggested_query(Some("u"), Some("nope")).unwrap_err(),
        json!({"error": "Unknown filter type", "status": 400})
    );
    assert_eq!(normalize_catalog_payload(&json!({"data": [1]})), vec![json!(1)]);
    assert_eq!(normalize_catalog_payload(&json!({"models": [2]})), vec![json!(2)]);
    assert_eq!(normalize_catalog_payload(&json!({"providers": [3]})), vec![json!({"providers": [3]})]);
    assert!(normalize_catalog_payload(&json!("x")).is_empty());

    // openrouter-free (:10-19): free pricing + >=200k, sorted desc
    let models = json!([
        {"id": "a", "name": "A", "pricing": {"prompt": "0", "completion": "0"}, "context_length": 300000},
        {"id": "b", "pricing": {"prompt": "0.1", "completion": "0"}, "context_length": 999999},
        {"id": "c", "name": "C", "pricing": {"prompt": "0", "completion": "0"}, "context_length": 200000},
    ]);
    let out = filter_openrouter_free(models.as_array().unwrap());
    assert_eq!(out, vec![
        json!({"id": "a", "name": "A", "contextLength": 300000}),
        json!({"id": "c", "name": "C", "contextLength": 200000}),
    ]);

    // opencode-free (:21-24): -free suffix or big-pickle, dead model dropped
    let models = json!([{"id": "x-free"}, {"id": "big-pickle"}, {"id": "deepseek-v4-flash-free"}, {"id": "paid"}]);
    let out = filter_opencode_free(models.as_array().unwrap());
    assert_eq!(out, vec![json!({"id": "x-free", "name": "x-free"}), json!({"id": "big-pickle", "name": "big-pickle"})]);

    // minimax-code (:42-51)
    let models = json!([{"providers": [
        {"providerId": "other", "config": {"models": {"z": {"name": "Z"}}}},
        {"providerId": "minimax", "config": {"models": {
            "m1": {"name": "M1", "limit": {"context": 100}},
            "m2": {"limit": {"context": 50}},
            "": {"name": "blank"},
        }}},
    ]}]);
    let out = filter_minimax_code(models.as_array().unwrap());
    assert_eq!(out[0]["id"], json!("m1"));
    assert_eq!(out[0]["contextLength"], json!(100));
    assert_eq!(out[1], json!({"id": "m2", "name": "m2", "contextLength": 50}));

    // airforce-free (:53-57)
    let models = json!([
        {"id": "b:free", "supports_chat": true, "context_length": 10},
        {"id": "a", "tier": "free", "supports_chat": true, "media_type": "image"},
        {"id": "c", "tier": "free", "supports_chat": true},
    ]);
    let out = filter_airforce_free(models.as_array().unwrap());
    assert_eq!(out.len(), 2);
    assert_eq!(out[0]["id"], json!("b:free"));

    // opencode-go (:28-31): string ids only
    let models = json!([{"id": "a"}, {"id": 1}, {"x": 1}]);
    assert_eq!(
        suggested_models::filter_opencode_go(models.as_array().unwrap()),
        vec![json!({"id": "a", "name": "a"})]
    );
    assert!(apply_filter("nous-free", &[]).is_err());
}
