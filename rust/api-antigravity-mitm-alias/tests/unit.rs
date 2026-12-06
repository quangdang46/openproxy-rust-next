use api_antigravity_mitm_alias::{aliases_body, dns_gate, fetch_error_body, filter_mappings, save_error_body, validate_put_input};
use serde_json::json;

#[test]
fn put_validation() {
    assert_eq!(validate_put_input(&json!({})).unwrap_err().0, 400);
    assert_eq!(validate_put_input(&json!({"tool": "claude"})).unwrap_err().0, 400);
    // JS typeof null === "object": null mappings pass the gate.
    assert!(validate_put_input(&json!({"tool": "claude", "mappings": null})).is_ok());
    assert!(validate_put_input(&json!({"tool": "claude", "mappings": {}})).is_ok());
    assert_eq!(validate_put_input(&json!({"tool": "", "mappings": {}})).unwrap_err().0, 400);
}

#[test]
fn dns_gate_and_filter() {
    assert!(dns_gate("claude", &json!({"claude": true})).is_ok());
    assert_eq!(dns_gate("claude", &json!({})).unwrap_err().1,
        json!({"error": "DNS must be enabled for claude before editing model mappings"}));
    assert_eq!(filter_mappings(&json!({"opus": "  m1 ", "blank": "  ", "n": 3})),
        json!({"opus": "m1"}));
    assert_eq!(aliases_body(&json!({"a": 1})), json!({"aliases": {"a": 1}}));
    assert_eq!(fetch_error_body().0, 500);
    assert_eq!(save_error_body(), (500, json!({"error": "Failed to save aliases"})));
}
