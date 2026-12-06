use api_shutdown::{shutdown_gate, success_body};
use serde_json::json;

#[test]
fn production_banned() {
    let (s, b) = shutdown_gate("production", Some("k"), Some("Bearer k")).unwrap_err();
    assert_eq!(s, 403);
    assert_eq!(b, json!({"success": false, "message": "Not allowed in production"}));
}

#[test]
fn secret_required() {
    assert_eq!(shutdown_gate("development", None, None).unwrap_err().0, 401);
    assert_eq!(shutdown_gate("development", Some("k"), Some("Bearer wrong")).unwrap_err().0, 401);
    assert!(shutdown_gate("development", Some("k"), Some("Bearer k")).is_ok());
    assert_eq!(success_body(), json!({"success": true, "message": "Shutting down..."}));
}
