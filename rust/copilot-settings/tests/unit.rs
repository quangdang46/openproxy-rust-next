//! Expectations from `route.js:34,39`.

use copilot_settings::{get_9_router_entry, has_9_router_config};
use serde_json::json;

#[test]
fn entry_lookup() {
    let cfg = json!([{"name": "Other"}, {"name": "9Router", "url": "http://localhost:20128"}]);
    assert!(has_9_router_config(&cfg));
    assert_eq!(get_9_router_entry(&cfg).unwrap()["url"], json!("http://localhost:20128"));
    assert!(!has_9_router_config(&json!([{"name": "Other"}])));
    assert!(!has_9_router_config(&json!({"name": "9Router"})));
    assert!(get_9_router_entry(&json!(null)).is_none());
}
