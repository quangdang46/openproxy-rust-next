//! Domain unit tests for the four SystemOne router helpers.

use serde_json::{Value, json};
use systemonerouter_rs::{
    build_choice_criteria, extract_prompt_state, order_models_by_choice,
    parse_system_one_route_answer,
};

#[test]
fn extract_latest_user_message() {
    let body = json!({"messages": [
        {"role": "user", "content": "first"},
        {"role": "assistant", "content": "reply"},
        {"role": "user", "content": [{"type": "text", "text": "second"},
                                     {"type": "image", "text": "ignored"}]}
    ]});
    let out = extract_prompt_state(&body, None).unwrap();
    assert_eq!(out, json!("second"));
}

#[test]
fn extract_falls_back_to_last_message_and_prompt() {
    // no user-ish message → latest message of any role
    let body = json!({"messages": [{"role": "assistant", "content": "only"}]});
    assert_eq!(extract_prompt_state(&body, None).unwrap(), json!("only"));
    // string prompt
    let body = json!({"prompt": "  hello  "});
    assert_eq!(extract_prompt_state(&body, None).unwrap(), json!("hello"));
    // nothing → ""
    assert_eq!(extract_prompt_state(&json!({}), None).unwrap(), json!(""));
    assert_eq!(extract_prompt_state(&json!(null), None).unwrap(), json!(""));
}

#[test]
fn extract_max_chars_slices_utf16_units() {
    let body = json!({"messages": [{"role": "user", "content": "abcdef"}]});
    let out = extract_prompt_state(&body, Some(&json!(3))).unwrap();
    assert_eq!(out, json!("abc"));
}

#[test]
fn criteria_unique_trimmed_models() {
    let out = build_choice_criteria(&json!([
        "gpt-4", "  gpt-4  ", "", "claude", 42, "gpt-4"
    ]))
    .unwrap();
    let o = out.as_object().unwrap();
    assert_eq!(o.len(), 2);
    assert!(o.contains_key("gpt-4") && o.contains_key("claude"));
    assert!(o.values().all(Value::is_null));
    // non-array → {}
    assert_eq!(
        build_choice_criteria(&json!("x")).unwrap(),
        json!({})
    );
}

#[test]
fn parse_route_answer_extracts_fields() {
    let out = parse_system_one_route_answer(&json!({
        "answers": {"route": {
            "choice": "  gpt-4  ",
            "confidence": 0.9,
            "probabilities": {"gpt-4": 0.9, "claude": "0.1", "bad": "x", "__proto__": 1}
        }}
    }))
    .unwrap();
    assert_eq!(out["choice"], json!("gpt-4"));
    assert_eq!(out["confidence"], json!(0.9));
    let p = out["probabilities"].as_object().unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(p["claude"], json!(0.1)); // string coerced via Number()
    // missing route → null
    assert_eq!(
        parse_system_one_route_answer(&json!({"answers": {}})).unwrap(),
        Value::Null
    );
    assert_eq!(
        parse_system_one_route_answer(&json!(null)).unwrap(),
        Value::Null
    );
}

#[test]
fn order_models_choice_first_rest_by_probability() {
    let models = json!(["a", "b", "c", "a"]);
    let choice = json!({"choice": "b", "probabilities": {"a": 0.5, "c": 0.9}});
    let out = order_models_by_choice(&models, &choice).unwrap();
    assert_eq!(out, json!(["b", "c", "a", "a"]));
    // choice absent → unchanged
    let out2 = order_models_by_choice(&models, &json!({})).unwrap();
    assert_eq!(out2, models);
    // choice not a member → unchanged
    let out3 = order_models_by_choice(&models, &json!({"choice": "z"})).unwrap();
    assert_eq!(out3, models);
    // single-element / non-array passthrough
    assert_eq!(
        order_models_by_choice(&json!(["x"]), &choice).unwrap(),
        json!(["x"])
    );
}
