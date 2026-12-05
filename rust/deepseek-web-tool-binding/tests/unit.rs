//! Typed unit tests for the DeepSeek web tool-binding helpers.

use deepseek_web_tool_binding::{
    as_record, has_malformed_deep_seek_tool_intent, has_malformed_deep_seek_tool_markup,
};
use serde_json::{Value, json};

#[test]
fn as_record_passes_objects_through() {
    let obj = json!({"a": {"b": "c"}});
    assert_eq!(as_record(&obj), Some(&obj));
    assert_eq!(as_record(&json!({})), Some(&json!({})));
}

#[test]
fn as_record_maps_non_objects_to_none() {
    for v in [
        Value::Null,
        json!(0),
        json!("x"),
        json!(true),
        json!([]),
        json!([1, 2]),
    ] {
        assert_eq!(as_record(&v), None, "input {v}");
    }
}

#[test]
fn markup_detects_dsml_and_tool_tags() {
    assert!(has_malformed_deep_seek_tool_markup(&json!(
        "prefix </｜｜DSML｜｜ calls> suffix"
    ))
    .unwrap());
    assert!(has_malformed_deep_seek_tool_markup(&json!("<tool_call>"))
        .unwrap());
    assert!(!has_malformed_deep_seek_tool_markup(&json!("plain text")).unwrap());
    assert!(!has_malformed_deep_seek_tool_markup(&json!("   ")).unwrap());
}

#[test]
fn markup_non_string_is_false() {
    for v in [Value::Null, json!(0), json!(true), json!([]), json!({})] {
        assert!(!has_malformed_deep_seek_tool_markup(&v).unwrap(), "input {v}");
    }
}

#[test]
fn intent_false_for_non_string_text() {
    for v in [Value::Null, json!(0), json!(true), json!([]), json!({})] {
        assert!(
            !has_malformed_deep_seek_tool_intent(&v, &json!([])).unwrap(),
            "input {v}"
        );
    }
}
