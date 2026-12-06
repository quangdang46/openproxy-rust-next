//! Pure cores ported from
//! `src/app/api/auth/oidc/start/route.js` and
//! `lib/auth/oidc.js` (`getPublicOrigin`, cookie options, error
//! redirect); runtime config, discovery fetch and PKCE generation
//! stay JS. `buildOidcAuthorizationUrl` is already ported in
//! `rust/lib-auth`.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

fn trim_trailing_slashes(s: &str) -> String {
    s.trim_end_matches('/').to_string()
}

/// `getPublicOrigin(request)` (`oidc.js:24`) over explicit inputs:
/// env base URL first (no settings layer here), then forwarded
/// proto/host, then request origin.
pub fn get_public_origin(
    env_base_url: Option<&str>,
    env_next_public_base_url: Option<&str>,
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    request_origin: Option<&str>,
    request_protocol: Option<&str>,
) -> Option<String> {
    let configured = env_base_url
        .filter(|s| !s.is_empty())
        .or_else(|| env_next_public_base_url.filter(|s| !s.is_empty()));
    if let Some(c) = configured {
        return Some(trim_trailing_slashes(c));
    }
    let host_val = forwarded_host
        .filter(|s| !s.is_empty())
        .or_else(|| host.filter(|s| !s.is_empty()));
    if let Some(h) = host_val {
        let proto_raw = forwarded_proto
            .filter(|s| !s.is_empty())
            .or_else(|| request_protocol.filter(|s| !s.is_empty()))
            .unwrap_or("http:");
        let protocol = proto_raw.strip_suffix(':').unwrap_or(proto_raw);
        return Some(trim_trailing_slashes(&format!("{protocol}://{h}")));
    }
    request_origin.map(trim_trailing_slashes)
}

/// Cookie base options (`route.js:36-43`); `secure` is the
/// `shouldUseSecureCookie` verdict passed in.
pub fn cookie_options(secure: bool) -> Value {
    json!({"httpOnly": true, "secure": secure, "sameSite": "lax", "path": "/", "maxAge": 600})
}

/// Cookie names set at start (`route.js:44-46`).
pub const START_COOKIES: &[&str] = &["oidc_state", "oidc_nonce", "oidc_code_verifier"];

/// Not-configured redirect (`route.js:15`).
pub fn not_configured_redirect(origin: &str) -> String {
    format!("{}/login?error=oidc_not_configured", trim_trailing_slashes(origin))
}

/// Error redirect (`route.js:49`).
pub fn error_redirect(origin: &str, message: Option<&str>) -> String {
    let msg = message.filter(|m| !m.is_empty()).unwrap_or("oidc_start_failed");
    let mut enc = String::new();
    for &b in msg.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => enc.push(b as char),
            _ => enc.push_str(&format!("%{b:02X}")),
        }
    }
    format!("{}/login?error={enc}", trim_trailing_slashes(origin))
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (discovery/PKCE IO) stays JS".to_string())
}
