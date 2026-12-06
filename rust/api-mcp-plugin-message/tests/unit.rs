use api_mcp_plugin_message::{error_body, unknown_plugin_body};
use serde_json::json;

#[test]
fn bodies() {
    assert_eq!(unknown_plugin_body("foo"), (404, json!({"error": "Unknown plugin: foo"})));
    assert_eq!(error_body(Some("boom")), (500, json!({"error": "boom"})));
    assert_eq!(error_body(None), (500, json!({"error": ""})));
}
