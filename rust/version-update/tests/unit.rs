use version_update::{success_body, update_gate};
use serde_json::json;

#[test]
fn gate() {
    let (s, b) = update_gate("development").unwrap_err();
    assert_eq!(s, 403);
    assert_eq!(b, json!({"success": false, "message": "Update is only available in production build (9router CLI)"}));
    assert!(update_gate("production").is_ok());
    assert_eq!(success_body(), json!({"success": true, "message": "Updater started. This app will exit shortly."}));
}
