//! Unit tests for the typed capacity-adapter API.

use capacityadapter_rs::*;
use serde_json::json;

#[test]
fn config_and_strategy() {
    let settings = json!({"capacityAdapter": {"providers": {}}});
    let _ = get_capacity_adapter_config(json!("openai"), settings.clone()).unwrap();
    let _ = get_capacity_adapter_models(settings.clone()).unwrap();
    let _ = get_capacity_adapter_strategy(json!("openai"), settings.clone()).unwrap();
    let _ = get_active_adapter_strategy(json!(["vision"]), settings).unwrap();
}

#[test]
fn strip_history_passthrough() {
    // no messages/input/contents → null plan (wrapper returns body)
    assert_eq!(
        strip_history_for_context(json!({"foo": 1}), json!(1000)).unwrap(),
        json!(null)
    );
    // non-object body throws like the JS original
    assert!(strip_history_for_context(json!(null), json!(1)).is_err());
}
