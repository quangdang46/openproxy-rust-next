//! Typed unit tests for shared-utils.

use serde_json::{Value, json};
use shared_utils::*;

#[test]
fn api_key_parse_crc() {
    // Old format: sk-<keyId> (2 parts).
    let v = parse_api_key("sk-abc123".to_string()).unwrap().unwrap();
    assert_eq!(v["isNewFormat"], json!(false));
    assert_eq!(v["keyId"], json!("abc123"));
    // Non sk- / wrong shape → None.
    assert!(parse_api_key("nope".to_string()).unwrap().is_none());
    assert!(parse_api_key("sk-a-b-c-d-e".to_string()).unwrap().is_none());
    assert!(verify_api_key_crc("sk-abc123".to_string()).unwrap());
    assert!(is_new_format_key("sk-abc123".to_string()).unwrap() == false);
}

#[test]
fn cn_variadic() {
    // falsy filtered, rest String()-coerced, whitespace collapsed.
    assert_eq!(cn(Some(vec![json!(null), json!("a"), json!("b")])).unwrap(), json!("a b"));
    assert_eq!(cn(Some(vec![])).unwrap(), json!(""));
    assert_eq!(cn(None).unwrap(), json!(""));
    assert_eq!(
        cn(Some(vec![json!({"x": 1}), json!(0)])).unwrap(),
        json!("[object Object]")
    );
}

#[test]
fn status_and_errors() {
    assert_eq!(
        get_status_variant(json!(false), json!("active")).unwrap(),
        json!("default")
    );
    assert_eq!(
        get_status_variant(json!(true), json!("active")).unwrap(),
        json!("success")
    );
    assert_eq!(get_error_code("boom 404 here".to_string()).unwrap(), Some("404".to_string()));
    assert_eq!(get_error_code("".to_string()).unwrap(), None);
}

#[test]
fn key_access_columns() {
    let v = key_access_to_columns(json!({"restricted": true, "allow": ["a"]})).unwrap();
    assert!(v.is_object());
    let back = key_access_from_columns(v[0].clone(), v[1].clone()).unwrap();
    assert!(back.is_object());
    // invalid input shape → ok:false envelope.
    let bad = validate_key_access_input(json!(5)).unwrap();
    assert_eq!(bad["ok"], json!(false));
}

#[test]
fn proxy_pool_selection() {
    let pools = json!([{"id": "p1", "isActive": true}, {"id": "p2", "isActive": false}]);
    let sel = get_visible_proxy_pool_selection(pools.clone(), json!([])).unwrap();
    assert!(sel.is_array() || sel.is_object());
    let filtered = filter_proxy_pools(pools, json!("enabled")).unwrap();
    assert!(filtered.is_array());
}
