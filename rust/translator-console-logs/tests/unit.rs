//! Expectations from `route.js:9,19`.

use serde_json::json;
use translator_console_logs::{delete_envelope, get_envelope};

#[test]
fn envelopes() {
    assert_eq!(get_envelope(&json!(["a"])), json!({"success": true, "logs": ["a"]}));
    assert_eq!(delete_envelope(), json!({"success": true}));
}
