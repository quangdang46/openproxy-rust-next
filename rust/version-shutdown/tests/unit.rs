use serde_json::json;
use version_shutdown::success_body;

#[test]
fn body() {
    assert_eq!(success_body(), json!({"success": true, "message": "Shutting down for manual update..."}));
}
