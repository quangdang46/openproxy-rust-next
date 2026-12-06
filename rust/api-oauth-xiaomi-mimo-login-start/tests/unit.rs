use api_oauth_xiaomi_mimo_login_start::{error_body, mask_egress, select_egress, select_region, session_cookie_options, success_body, unexpected_login_body, unexpected_me_body, LOCAL_PROXY_PORTS, SESSION_COOKIE, SESSION_TTL_MS};
use serde_json::json;

#[test]
fn region_and_egress() {
    assert_eq!(select_region(Some("SGP")), "sgp");
    assert_eq!(select_region(Some("xx")), "cn");
    assert_eq!(select_region(None), "cn");
    assert_eq!(select_egress("cn", Some("http://127.0.0.1:7890")), (None, "direct"));
    assert_eq!(select_egress("sgp", Some("http://127.0.0.1:7890")), (Some("http://127.0.0.1:7890".to_string()), "local-probe"));
    assert_eq!(select_egress("sgp", None), (None, "direct"));
}

#[test]
fn masking_and_bodies() {
    assert_eq!(mask_egress(Some("http://user:pass@127.0.0.1:7890")), "http://***@127.0.0.1:7890");
    assert_eq!(mask_egress(Some("http://127.0.0.1:7890")), "http://127.0.0.1:7890");
    assert_eq!(mask_egress(None), "");
    assert_eq!(unexpected_me_body(502).1["error"], "Unexpected me response (502) \u{2014} no account redirect");
    assert_eq!(unexpected_login_body(500).1["error"], "Unexpected serviceLogin response (500)");
    assert_eq!(success_body("st", "/p", "cn"), json!({"success": true, "state": "st", "pageUrl": "/p", "region": "cn"}));
    assert_eq!(session_cookie_options(), json!({"path": "/", "httpOnly": true, "sameSite": "lax", "maxAge": 900}));
    assert_eq!(error_body(None), (500, json!({"error": "login start failed"})));
    assert_eq!(SESSION_COOKIE, "9r_mimo_login");
    assert_eq!(SESSION_TTL_MS, 900_000);
    assert_eq!(LOCAL_PROXY_PORTS.len(), 8);
}
