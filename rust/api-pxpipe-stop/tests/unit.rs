use api_pxpipe_stop::{error_body, stop_body};
use serde_json::json;

#[test]
fn overlay() {
    assert_eq!(stop_body(true, &json!({"running": false, "mode": "library"})),
        json!({"stopped": true, "running": false, "mode": "library"}));
    assert_eq!(error_body("nope"), (500, json!({"error": "nope"})));
}
