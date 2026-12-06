use serde_json::json;
use tunnel_enable::{error_body, DNS_WARMUP_DELAY_MS};

#[test]
fn delay_and_catch() {
    assert_eq!(DNS_WARMUP_DELAY_MS, 8000);
    assert_eq!(error_body("boom"), (500, json!({"error": "boom"})));
}
