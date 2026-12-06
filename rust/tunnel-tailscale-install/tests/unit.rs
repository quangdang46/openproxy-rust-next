use serde_json::json;
use tunnel_tailscale_install::{done_data, error_data, progress_data, sse_frame, sudo_gate};

#[test]
fn gate() {
    assert!(sudo_gate(true, false, "").is_ok());
    assert!(sudo_gate(false, true, "").is_ok());
    assert!(sudo_gate(false, false, "pw").is_ok());
    assert_eq!(sudo_gate(false, false, "  ").unwrap_err(), (400, json!({"error": "Sudo password is required"})));
}

#[test]
fn sse_and_data() {
    assert_eq!(sse_frame("progress", &progress_data("half")), "event: progress\ndata: {\"message\":\"half\"}\n\n");
    assert_eq!(done_data(Some("http://x")), json!({"success": true, "authUrl": "http://x"}));
    assert_eq!(done_data(Some("")), json!({"success": true, "authUrl": null}));
    assert_eq!(done_data(None), json!({"success": true, "authUrl": null}));
    assert_eq!(error_data("Sorry, try again"), json!({"error": "Wrong sudo password"}));
    assert_eq!(error_data("disk full"), json!({"error": "disk full"}));
}
