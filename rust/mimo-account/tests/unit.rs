//! Typed unit tests for `resolve_mimo_server_base`.

use mimo_account::resolve_mimo_server_base;
use serde_json::{json, Value};

const SGP: &str = "https://mimo-server-sgp.xiaomimimo.com";

fn base(data: Value) -> &'static str {
    resolve_mimo_server_base(Some(&data))
}

#[test]
fn regions_map_to_clusters() {
    assert_eq!(base(json!({"region": "cn"})), "https://mimo-server-cn.xiaomimimo.com");
    assert_eq!(base(json!({"region": "CN"})), "https://mimo-server-cn.xiaomimimo.com");
    assert_eq!(base(json!({"region": "ams"})), "https://mimo-server-ams.xiaomimimo.com");
    assert_eq!(base(json!({"region": "ru"})), "https://mimo-server-ru.xiaomimimo.com");
    assert_eq!(base(json!({"region": "in"})), "https://mimo-server-in.xiaomimimo.com");
    assert_eq!(base(json!({"region": "sgp"})), SGP);
}

#[test]
fn absent_or_falsy_region_defaults_to_sgp() {
    assert_eq!(resolve_mimo_server_base(None), SGP);
    assert_eq!(base(json!({})), SGP);
    assert_eq!(base(json!({"region": null})), SGP);
    assert_eq!(base(json!({"region": ""})), SGP);
    assert_eq!(base(json!({"region": false})), SGP);
    assert_eq!(base(json!({"region": 0})), SGP);
    assert_eq!(base(json!({"region": "XX"})), SGP);
    assert_eq!(base(json!({"region": " cn "})), SGP); // no trim in JS
}

#[test]
fn non_string_regions_follow_js_tostring() {
    // String(123) → "123" → unknown → SGP.
    assert_eq!(base(json!({"region": 123})), SGP);
    // String(["cn"]) → "cn" → CN cluster.
    assert_eq!(base(json!({"region": ["cn"]})), "https://mimo-server-cn.xiaomimimo.com");
    // String({}) → "[object Object]" → SGP.
    assert_eq!(base(json!({"region": {}})), SGP);
    assert_eq!(base(json!({"region": true})), SGP);
}

#[test]
fn non_object_provider_data_has_no_region() {
    // `.region` on primitives/arrays is undefined → SGP. Callers pass the
    // raw JSON; only objects expose `region`.
    assert_eq!(resolve_mimo_server_base(Some(&Value::Null)), SGP);
    assert_eq!(resolve_mimo_server_base(Some(&json!("x"))), SGP);
    assert_eq!(resolve_mimo_server_base(Some(&json!([]))), SGP);
}
