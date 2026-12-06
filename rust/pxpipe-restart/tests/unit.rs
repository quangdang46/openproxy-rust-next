use pxpipe_restart::error_body;
use serde_json::json;

#[test]
fn catch_body() {
    assert_eq!(error_body("boom", Some("E_LOAD")), (500, json!({"error": "boom", "code": "E_LOAD"})));
    assert_eq!(error_body("boom", None), (500, json!({"error": "boom", "code": null})));
}
