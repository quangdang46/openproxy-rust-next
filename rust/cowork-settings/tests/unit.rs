//! Expectations from `route.js:156,182,261` + `coworkPlugins.js:26`.

use cowork_settings::{build_custom_entries, build_local_bridge_entries, has_9_router};
use serde_json::json;

#[test]
fn bridge_entry_for_browsermcp() {
    let out = build_local_bridge_entries(&json!(["browsermcp", "nope"]));
    let arr = out.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["name"], json!("browsermcp"));
    assert_eq!(arr[0]["url"], json!("http://localhost:20128/api/mcp/browsermcp/sse"));
    assert_eq!(arr[0]["transport"], json!("sse"));
    assert_eq!(arr[0]["toolPolicy"]["browser_click"], json!("allow"));
    assert_eq!(arr[0]["toolPolicy"]["browsermcp-browser_click"], json!("allow"));
}

#[test]
fn bridge_skips_non_array_and_unknown() {
    assert_eq!(build_local_bridge_entries(&json!("browsermcp")), json!([]));
    assert_eq!(build_local_bridge_entries(&json!(null)), json!([]));
    assert_eq!(build_local_bridge_entries(&json!(["unknown"])), json!([]));
}

#[test]
fn custom_entries_default_transport() {
    let out = build_custom_entries(&json!([
        {"name": "mine", "url": "http://localhost:9999/mcp"},
        {"name": "bad"},
        {"url": "http://x"},
        {"name": "w", "url": "http://y", "transport": "http"}
    ]));
    let arr = out.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["transport"], json!("sse"));
    assert_eq!(arr[0]["custom"], json!(true));
    assert_eq!(arr[1]["transport"], json!("http"));
    assert_eq!(build_custom_entries(&json!(null)), json!([]));
}

#[test]
fn gateway_provider_detection() {
    assert!(has_9_router(&json!({"inferenceProvider": "gateway", "inferenceGatewayBaseUrl": "http://localhost:20128"})));
    assert!(!has_9_router(&json!({"inferenceProvider": "anthropic", "inferenceGatewayBaseUrl": "http://localhost:20128"})));
    assert!(!has_9_router(&json!({"inferenceProvider": "gateway"})));
    assert!(!has_9_router(&json!(null)));
}
