//! Expectations from `route.js:8`.

use headroom_stop::stop_status;
use serde_json::json;

#[test]
fn status_mapping() {
    assert_eq!(stop_status(&json!({"stopped": true})), 200);
    assert_eq!(stop_status(&json!({"stopped": false})), 409);
    assert_eq!(stop_status(&json!({})), 409);
}
