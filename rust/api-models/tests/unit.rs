//! Expectations from `src/app/api/models/route.js`.

use api_models::{alias_conflict, filter_custom, full_model, put_validation_error, routed_model, shape_custom};
use serde_json::{json, Map};

#[test]
fn model_strings() {
    // route.js:21-23
    assert_eq!(full_model("openai", "gpt-5"), "openai/gpt-5");
    assert_eq!(routed_model("oai", "gpt-5"), "oai/gpt-5");
}

#[test]
fn custom_filter() {
    // route.js:51-55: truthy id, kind llm, not shadowed by seen sets.
    let custom = vec![
        json!({"id": "custom-1", "providerAlias": "oai"}),
        json!({"id": "tts-1", "providerAlias": "el", "kind": "tts"}),
        json!({"providerAlias": "oai"}),
        json!({"id": "", "providerAlias": "oai"}),
        json!({"id": "shadowed", "providerAlias": "oai"}),
        json!({"id": "by-type", "providerAlias": "ocg", "type": "llm"}),
    ];
    let seen_full = vec!["oai/shadowed".to_string()];
    let kept = filter_custom(&custom, &seen_full, &[]);
    let ids: Vec<&str> = kept.iter().filter_map(|m| m["id"].as_str()).collect();
    assert_eq!(ids, vec!["custom-1", "by-type"]);
    // seenRouted also shadows (route.js:53).
    let kept2 = filter_custom(&custom, &[], &["oai/custom-1".to_string()]);
    assert!(!kept2.iter().any(|m| m["id"] == "custom-1"));
}

#[test]
fn shape_custom_row() {
    // route.js:56-76
    let m = json!({"id": "gpt-x", "providerAlias": "oai", "caps": {"vision": true}});
    let alias_to_id: Map<String, serde_json::Value> = [("oai".into(), json!("openai"))].into_iter().collect();
    let caps = json!({"vision": false, "contextWindow": 128000});
    let aliases: Map<String, serde_json::Value> = [("oai/gpt-x".into(), json!("My GPT"))].into_iter().collect();
    let (provider_id, shaped) = shape_custom(&m, &alias_to_id, &caps, &aliases);
    assert_eq!(provider_id, "openai"); // ALIAS_TO_ID (route.js:58)
    assert_eq!(shaped["fullModel"], json!("oai/gpt-x"));
    assert_eq!(shaped["routedModel"], json!("oai/gpt-x"));
    assert_eq!(shaped["name"], json!("gpt-x")); // m.name || m.id (route.js:63)
    assert_eq!(shaped["alias"], json!("My GPT"));
    assert_eq!(shaped["caps"]["vision"], json!(true)); // stored caps win (route.js:73)
    assert_eq!(shaped["caps"]["contextWindow"], json!(128000));
}

#[test]
fn put_validation_and_conflict() {
    // route.js:91-104
    assert!(put_validation_error(&json!({"model": "a/b"})).is_some());
    assert!(put_validation_error(&json!({"model": "", "alias": "x"})).is_some());
    assert!(put_validation_error(&json!({"model": "a/b", "alias": "x"})).is_none());
    let aliases: Map<String, serde_json::Value> = [("a/b".into(), json!("x")), ("c/d".into(), json!("y"))]
        .into_iter()
        .collect();
    assert!(alias_conflict(&aliases, "c/d", "x")); // same alias, different model
    assert!(!alias_conflict(&aliases, "a/b", "x")); // same model re-set
}
