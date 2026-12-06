use serde_json::json;
use tunnel_tailscale_disable::error_body;

#[test]
fn catch_body() {
    assert_eq!(error_body("boom"), (500, json!({"error": "boom"})));
}
