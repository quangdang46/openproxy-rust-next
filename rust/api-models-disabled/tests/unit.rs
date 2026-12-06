//! Expectations from `route.js:10-44`.

use api_models_disabled::{shape_enable_ids, shape_get_disabled, validate_disable, validate_enable};
use serde_json::json;

#[test]
fn get_filtering_by_provider_alias() {
    // route.js:12 `all[providerAlias] || []`
    let all = json!({"pa": ["m1"], "pb": []});
    assert_eq!(shape_get_disabled(&all, Some("pa")), json!({"ids": ["m1"]}));
    assert_eq!(shape_get_disabled(&all, Some("missing")), json!({"ids": []}));
    // Absent/empty param (searchParams.get null or "") returns the whole map.
    assert_eq!(shape_get_disabled(&all, None), json!({"disabled": all}));
    assert_eq!(shape_get_disabled(&all, Some("")), json!({"disabled": all}));
}

#[test]
fn post_validation() {
    // route.js:24 `if (!providerAlias || !Array.isArray(ids))`
    assert_eq!(validate_disable(&json!({"providerAlias": "pa", "ids": ["m"]})), None);
    assert_eq!(validate_disable(&json!({"providerAlias": "pa"})).unwrap()["error"], json!("providerAlias and ids[] required"));
    assert_eq!(validate_disable(&json!({"ids": []})).unwrap()["error"], json!("providerAlias and ids[] required"));
    assert_eq!(validate_disable(&json!({"providerAlias": "", "ids": []})).unwrap()["error"], json!("providerAlias and ids[] required"));
    assert_eq!(validate_disable(&json!({"providerAlias": "pa", "ids": "m"})).unwrap()["error"], json!("providerAlias and ids[] required"));
}

#[test]
fn delete_validation_and_ids() {
    // route.js:41-44
    assert_eq!(validate_enable(None).unwrap()["error"], json!("providerAlias required"));
    assert_eq!(validate_enable(Some(&json!(""))).unwrap()["error"], json!("providerAlias required"));
    assert_eq!(validate_enable(Some(&json!("pa"))), None);
    assert_eq!(shape_enable_ids(Some("m1")), json!(["m1"]));
    assert_eq!(shape_enable_ids(Some("")), json!([]));
    assert_eq!(shape_enable_ids(None), json!([]));
}
