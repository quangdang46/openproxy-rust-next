//! Pure cores ported from
//! `src/app/api/oauth/xiaomi-mimo/login/start/route.js`
//! (region selection, egress selection, 502/success bodies,
//! session-cookie options, egress log masking) and the session
//! constants in `src/lib/mimoLoginSession.js`; upstream hops and
//! cookie encoding stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// UA strings (`route.js:19-21`).
pub const API_UA: &str = "miNative PC/Normal Windows_NT/10.0.19045 SDKV/1.0.0 DEVT/PC DEVS/Windows APP/miaccount_desktop APPV/0.1.0";
pub const SSO_UA: &str = "MiClaw/1.0";
/// Local proxy probe ports (`route.js:22`).
pub const LOCAL_PROXY_PORTS: &[i64] = &[10808, 10809, 7890, 7891, 1080, 1081, 8080, 8888];
/// `SESSION_TTL_MS` (`mimoLoginSession.js:23`).
pub const SESSION_TTL_MS: i64 = 15 * 60 * 1000;
/// `SESSION_COOKIE` (`mimoLoginSession.js:22`).
pub const SESSION_COOKIE: &str = "9r_mimo_login";

/// Region selection (`route.js:73-79`): body region lowercased,
/// known clusters only, default `"cn"` (also on parse failure).
pub fn select_region(body_region: Option<&str>) -> String {
    let r = body_region.unwrap_or("").to_lowercase();
    match r.as_str() {
        "cn" | "sgp" | "ams" | "ru" | "in" => r,
        _ => "cn".to_string(),
    }
}

/// Egress selection (`route.js:87-94`): CN is always direct;
/// otherwise the probe result (parameter) wins when present.
pub fn select_egress(region: &str, probed: Option<&str>) -> (Option<String>, &'static str) {
    if region == "cn" {
        (None, "direct")
    } else {
        match probed {
            Some(p) => (Some(p.to_string()), "local-probe"),
            None => (None, "direct"),
        }
    }
}

/// Credential masking for logs (`route.js:125`):
/// `//[^@/]+@` → `//***@`.
pub fn mask_egress(egress: Option<&str>) -> String {
    match egress {
        None => String::new(),
        Some(e) => {
            if let Some(idx) = e.find("//") {
                let after = &e[idx + 2..];
                if let Some(at) = after.find('@') {
                    if !after[..at].contains('/') {
                        return format!("{}//***@{}", &e[..idx], &after[at + 1..]);
                    }
                }
            }
            e.to_string()
        }
    }
}

/// Hop-1 502 body (`route.js:100-104`).
pub fn unexpected_me_body(status: i64) -> (u16, Value) {
    (502, json!({"error": format!("Unexpected me response ({status}) \u{2014} no account redirect")}))
}

/// Hop-2 502 body (`route.js:111-115`).
pub fn unexpected_login_body(status: i64) -> (u16, Value) {
    (502, json!({"error": format!("Unexpected serviceLogin response ({status})")}))
}

/// Success body (`route.js:128`).
pub fn success_body(state: &str, page_url: &str, region: &str) -> Value {
    json!({"success": true, "state": state, "pageUrl": page_url, "region": region})
}

/// Session-cookie options (`route.js:129-134`).
pub fn session_cookie_options() -> Value {
    json!({"path": "/", "httpOnly": true, "sameSite": "lax", "maxAge": 15 * 60})
}

/// Catch body (`route.js:138`): message or `"login start failed"`.
pub fn error_body(message: Option<&str>) -> (u16, Value) {
    let m = message.filter(|s| !s.is_empty()).unwrap_or("login start failed");
    (500, json!({"error": m}))
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (upstream login hops) stays JS".to_string())
}
