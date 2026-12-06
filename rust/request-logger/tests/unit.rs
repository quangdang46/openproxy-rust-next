//! Expectations from `requestLogger.js:24,47,73`.

use request_logger::{format_timestamp, mask_sensitive_headers, safe_model};
use serde_json::json;

#[test]
fn timestamp_and_slug() {
    assert_eq!(format_timestamp(2025, 12, 28, 14, 30, 45, 123), "20251228_143045_123");
    assert_eq!(format_timestamp(2026, 1, 2, 3, 4, 5, 7), "20260102_030405_007");
    assert_eq!(safe_model(Some("org/model:v2")), "org-model-v2");
    assert_eq!(safe_model(Some("")), "unknown");
    assert_eq!(safe_model(None), "unknown");
}

#[test]
fn masking_is_passthrough() {
    let h = json!({"authorization": "Bearer secret-token-value"});
    assert_eq!(mask_sensitive_headers(Some(&h)), h);
    assert_eq!(mask_sensitive_headers(None), json!({}));
}
