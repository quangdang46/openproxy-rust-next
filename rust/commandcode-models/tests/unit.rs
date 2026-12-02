//! Typed domain tests for `parse_command_code_models`.

use commandcodemodels_rs::{CommandCodeModel, parse_command_code_models};
use serde_json::{Value, json};

fn parse(data: Value) -> Vec<CommandCodeModel> {
    parse_command_code_models(&data)
}

#[test]
fn keeps_only_truthy_id_and_not_hidden() {
    let data = json!({"data": [
        {"id": "a"},
        {"id": ""},
        {"id": 0},
        {"name": "no-id"},
        {"id": "b", "hidden": true},
        {"id": "c", "hidden": 0},
        "not-an-object",
        42,
        null,
    ]});
    let out = parse(data);
    let ids: Vec<&Value> = out.iter().map(|m| &m.id).collect();
    assert_eq!(ids, vec![&json!("a"), &json!("c")]);
}

#[test]
fn non_array_data_yields_empty() {
    assert!(parse(json!({"data": 0})).is_empty());
    assert!(parse(json!({"data": {}})).is_empty());
    assert!(parse(json!({})).is_empty());
    assert!(parse(Value::Null).is_empty());
    assert!(parse(json!([])).is_empty());
}

#[test]
fn name_falls_back_display_label_name_id() {
    let data = json!({"data": [
        {"id": "i1", "display": {"label": "  ", "description": "d"}, "name": "nm"},
        {"id": "i2", "display": {"label": ""}, "name": ""},
        {"id": "i3", "name": 7},
    ]});
    let out = parse(data);
    // "  " is truthy (non-empty string) — JS `||` does not trim.
    assert_eq!(out[0].name, json!("  "));
    assert_eq!(out[0].description, json!("d"));
    // label "" falsy, name "" falsy → id.
    assert_eq!(out[1].name, json!("i2"));
    // name 7 truthy.
    assert_eq!(out[2].name, json!(7));
}

#[test]
fn description_defaults_null_and_falsy_becomes_null() {
    let data = json!({"data": [
        {"id": "a", "display": {"description": ""}},
        {"id": "b", "display": {"description": 0}},
        {"id": "c"},
        {"id": "d", "display": "not-an-object"},
    ]});
    let out = parse(data);
    for m in &out {
        assert_eq!(m.description, Value::Null);
    }
}

#[test]
fn context_length_verbatim_and_max_output_nullish() {
    let data = json!({"data": [
        {"id": "a", "context_length": "128000", "maxOutputTokens": 8192},
        {"id": "b", "context_length": null, "maxOutputTokens": null},
        {"id": "c"},
    ]});
    let out = parse(data);
    assert_eq!(out[0].context_length, Some(json!("128000")));
    assert_eq!(out[0].max_output_tokens, Some(json!(8192)));
    // explicit null context_length is kept verbatim; null maxOutput → undefined.
    assert_eq!(out[1].context_length, Some(Value::Null));
    assert_eq!(out[1].max_output_tokens, None);
    assert_eq!(out[2].context_length, None);
    assert_eq!(out[2].max_output_tokens, None);
}

#[test]
fn is_vl_and_is_reasoning_flags() {
    let data = json!({"data": [
        {"id": "a", "inputModalities": ["text", "image"], "reasoningEfforts": []},
        {"id": "b", "inputModalities": "image", "reasoningEfforts": [null]},
        {"id": "c", "inputModalities": ["IMAGE"], "reasoningEfforts": {}},
    ]});
    let out = parse(data);
    assert!(out[0].is_vl);
    assert!(!out[0].is_reasoning);
    // non-array inputModalities → [] → not VL; non-empty efforts array → reasoning.
    assert!(!out[1].is_vl);
    assert!(out[1].is_reasoning);
    // SameValueZero: "IMAGE" !== "image"; non-array efforts → [].
    assert!(!out[2].is_vl);
    assert!(!out[2].is_reasoning);
}

#[test]
fn to_value_omits_undefined_fields_like_json_stringify() {
    let data = json!({"data": [{"id": "a"}]});
    let out = parse(data);
    let v = out[0].to_value();
    let obj = v.as_object().unwrap();
    assert!(!obj.contains_key("contextLength"));
    assert!(!obj.contains_key("maxOutputTokens"));
    assert_eq!(obj["description"], Value::Null);
    assert_eq!(obj["isVL"], Value::Bool(false));
}
