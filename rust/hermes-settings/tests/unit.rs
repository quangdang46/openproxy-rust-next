//! Typed tests; expectations pinned to `cases.jsonl` rows.

use hermes_settings::{build_model_block, get_hermes_root, is_valid_profile_name, parse_model_block, upsert_delegation_block};
use serde_json::json;

#[test]
fn hermes_root_object_passthrough() {
    // Corpus row: getHermesRoot({a:b}) -> {a:b}
    assert_eq!(get_hermes_root(&json!({"a": "b"})).unwrap(), json!({"a": "b"}));
}

#[test]
fn null_profile_name_invalid_and_parse_null() {
    // Corpus rows: isValidProfileName(null) -> false; parseModelBlock("x") -> null
    assert_eq!(is_valid_profile_name(&json!(null)).unwrap(), json!(false));
    assert_eq!(parse_model_block(&json!("x")).unwrap(), serde_json::Value::Null);
}

#[test]
fn model_block_template() {
    // Corpus row: buildModelBlock({a:b}, true) -> template with [object Object]/true
    let out = build_model_block(&json!({"a": "b"}), &json!(true)).unwrap();
    let s = out.as_str().unwrap_or_default();
    assert!(s.starts_with("model:"), "out={s}");
    assert!(s.contains("[object Object]"), "out={s}");
}

#[test]
fn upsert_delegation_nonstring_yaml_errors() {
    // Corpus row: upsertDelegationBlock([], {a:b}) -> "yaml.endsWith is not a function"
    let err = upsert_delegation_block(&json!([]), &json!({"a": "b"})).unwrap_err();
    assert!(err.contains("endsWith"), "err={err}");
}
