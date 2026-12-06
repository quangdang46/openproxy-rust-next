use mimo_login_status::{poll_verdict, SESSION_COOKIE};
use serde_json::json;

#[test]
fn cookie_name() {
    assert_eq!(SESSION_COOKIE, "9r_mimo_login");
}

#[test]
fn verdicts() {
    assert_eq!(poll_verdict(None, None, None), (404, json!({"status": "expired"})));
    let sess = json!({"state": "s1", "status": "pending", "region": "sgp"});
    assert_eq!(poll_verdict(Some("other"), Some(&sess), None).0, 404);
    assert_eq!(poll_verdict(Some("s1"), Some(&sess), None), (200, json!({"status": "pending", "region": "sgp"})));
    assert_eq!(poll_verdict(None, Some(&sess), Some(&json!({"passToken": "t", "userId": "u", "cUserId": "c"}))),
        (200, json!({"status": "done", "region": "sgp", "passToken": "t", "userId": "u", "cUserId": "c"})));
    let done_sess = json!({"state": "s1", "status": "done", "region": "cn"});
    assert_eq!(poll_verdict(None, Some(&done_sess), None), (200, json!({"status": "error", "error": "session captured but passToken missing"})));
}
