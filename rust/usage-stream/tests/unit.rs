// serde_json::Value unused anchor

use usage_stream::{overlay_quick, ping_frame, stats_frame};
use serde_json::{json, Value};

#[test]
fn overlay_and_frames() {
    let o = overlay_quick(&json!({"total": 5}), &json!(2), &json!([1]), &Value::Null);
    assert_eq!(o, json!({"total": 5, "activeRequests": 2, "recentRequests": [1], "errorProvider": null}));
    assert_eq!(stats_frame(&json!({"a": 1})), "data: {\"a\":1}\n\n");
    assert_eq!(ping_frame(), ": ping\n\n");
}
