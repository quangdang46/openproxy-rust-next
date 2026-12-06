//! Expectations from `route.js:17-31`.

use usage_providers::{resolve_provider_name, shape_providers};
use serde_json::json;

#[test]
fn node_name_wins_then_config_then_id() {
    // route.js:24-28
    let id = json!("p1");
    assert_eq!(resolve_provider_name(&id, Some(&json!("Node A")), Some(&json!("Cfg"))), json!("Node A"));
    assert_eq!(resolve_provider_name(&id, Some(&json!("")), Some(&json!("Cfg"))), json!("Cfg"));
    assert_eq!(resolve_provider_name(&id, None, Some(&json!("Cfg"))), json!("Cfg"));
    assert_eq!(resolve_provider_name(&id, None, None), json!("p1"));
    assert_eq!(resolve_provider_name(&id, None, Some(&json!(null))), json!("p1"));
}

#[test]
fn providers_response_shape() {
    // route.js:33 `{ providers }`
    let ids = vec![json!("p1"), json!("p2")];
    let node_map = json!({"p1": "Node A"});
    let config = json!({"p2": "Provider Two"});
    assert_eq!(
        shape_providers(&ids, &node_map, &config),
        json!({"providers": [{"id": "p1", "name": "Node A"}, {"id": "p2", "name": "Provider Two"}]})
    );
    assert_eq!(shape_providers(&[], &json!({}), &json!({})), json!({"providers": []}));
}
