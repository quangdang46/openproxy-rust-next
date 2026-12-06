use serde_json::json;
use tunnel_disable::error_body;

#[test]
fn catch_body() {
    assert_eq!(error_body("cloudflared missing"), (500, json!({"error": "cloudflared missing"})));
}
