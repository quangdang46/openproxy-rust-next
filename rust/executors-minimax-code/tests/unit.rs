use executors_minimax_code::{classify_quota_response, quota_re_matches};
use serde_json::json;

#[test]
fn quota_marker() {
    assert!(quota_re_matches("Insufficient balance"));
    assert!(quota_re_matches("额度不足"));
    assert!(!quota_re_matches("authentication failed"));
}

#[test]
fn classify() {
    assert_eq!(classify_quota_response(json!(200), json!("x")).unwrap(), json!({"kind": "input"}));
    assert_eq!(classify_quota_response(json!(429), json!("quota")).unwrap()["kind"], "passthrough");
    assert_eq!(classify_quota_response(json!(402), json!("denied")).unwrap()["kind"], "passthrough");
    let r = classify_quota_response(json!(403), json!("{\"message\":\"quota out\"}")).unwrap();
    assert_eq!(r["kind"], "rate-limit");
    assert_eq!(r["status"], 429);
    assert!(r["body"].as_str().unwrap().contains("usage limit reached: quota out"));
    let r2 = classify_quota_response(json!(402), json!("balance exhausted")).unwrap();
    assert!(r2["body"].as_str().unwrap().contains("usage limit reached: balance exhausted"));
}
