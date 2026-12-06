use serde_json::json;
use tailscale_check::{error_body, status_body, PROBE_TIMEOUT_MS};

#[test]
fn shaping() {
    assert_eq!(PROBE_TIMEOUT_MS, 1500);
    let b = status_body(true, false, true, false, true, "darwin", true);
    assert_eq!(b, json!({"installed": true, "loggedIn": true, "platform": "darwin", "brewAvailable": false, "daemonRunning": true, "customDaemonRunning": true, "systemDaemonRunning": false, "hasCachedPassword": true}));
    let b2 = status_body(true, false, false, false, true, "linux", false);
    assert_eq!(b2["daemonRunning"], json!(false));
    assert_eq!(b2["loggedIn"], json!(false));
    assert_eq!(error_body("x"), (500, json!({"error": "x"})));
}
