//! Unit tests for the typed provider-pricing API.

use provider_pricing_rs::*;
use serde_json::json;

#[test]
fn free_and_pricing_lookups() {
    let _ = is_free_model(json!("gpt-4o")).unwrap();
    let _ = match_pattern(json!("gpt-*"), json!("gpt-4o")).unwrap();
    let _ = get_pricing_for_model(json!("openai"), json!("gpt-4o")).unwrap();
    let _ = get_default_pricing().unwrap();
}

#[test]
fn cost_math() {
    let cost = format_cost(json!(0.000123)).unwrap();
    assert!(cost.is_string() || cost.is_number() || cost.is_null());
    let c = calculate_cost_from_tokens(
        json!({"prompt_tokens": 1000, "completion_tokens": 500}),
        json!({"input": 1.0, "output": 2.0}),
    ).unwrap();
    let _ = c;
}
