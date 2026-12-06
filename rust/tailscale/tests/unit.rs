use serde_json::json;
use tailscale::{funnel_running, install_done_data, install_error_message, sse_frame, sudo_required_body, HEALTH_DNS_TIMEOUT_MS, HEALTH_ENABLE_TIMEOUT_MS, HEALTH_FETCH_TIMEOUT_MS, HEALTH_INTERVAL_MS, HEALTH_TIMEOUT_MS};

#[test]
fn pure_helpers() {
    assert_eq!((HEALTH_INTERVAL_MS, HEALTH_TIMEOUT_MS, HEALTH_ENABLE_TIMEOUT_MS, HEALTH_FETCH_TIMEOUT_MS, HEALTH_DNS_TIMEOUT_MS), (2000, 180_000, 20_000, 8000, 3000));
    assert!(funnel_running("{\"AllowFunnel\":{\"x\":{}}}"));
    assert!(!funnel_running("{\"AllowFunnel\":{}}"));
    assert!(!funnel_running("not json"));
    assert_eq!(sse_frame("done", &json!({"success": true})), "event: done\ndata: {\"success\":true}\n\n");
    assert_eq!(install_error_message("Sorry, try again"), "Wrong sudo password");
    assert_eq!(install_error_message("incorrect password"), "Wrong sudo password");
    assert_eq!(install_error_message("boom"), "boom");
    assert_eq!(sudo_required_body(), (400, json!({"error": "Sudo password is required"})));
    assert_eq!(install_done_data(Some("http://a")), json!({"success": true, "authUrl": "http://a"}));
    assert_eq!(install_done_data(None), json!({"success": true, "authUrl": null}));
}
