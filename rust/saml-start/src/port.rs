//! Pure cores ported from `src/app/api/auth/saml/start/route.js`
//! and `lib/auth/saml.js` (`getSamlBaseUrl`, trailing-slash trim,
//! not-configured redirect, cookie options); settings DB read and
//! SAML request generation stay JS. `isSamlConfigured` itself is
//! already ported in `rust/lib-auth` — the verdict is a parameter.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `trimTrailingSlashes` (`saml.js:57`).
pub fn trim_trailing_slashes(s: &str) -> String {
    s.trim_end_matches('/').to_string()
}

/// `getSamlBaseUrl(request, settings)` (`saml.js:61`) over explicit
/// inputs: `settings_base_url` (already trimmed by caller logic
/// here via JS `(settings?.baseUrl || "").trim()`), `env_base_url`,
/// `env_next_public_base_url`, forwarded proto/host, host, and the
/// request URL/origin. Fallback `http://localhost:20128`.
pub fn get_saml_base_url(
    settings_base_url: &str,
    env_base_url: Option<&str>,
    env_next_public_base_url: Option<&str>,
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    request_origin: Option<&str>,
    request_protocol: Option<&str>,
) -> String {
    let configured = env_base_url
        .filter(|s| !s.is_empty())
        .or_else(|| env_next_public_base_url.filter(|s| !s.is_empty()))
        .unwrap_or("");
    if !configured.is_empty() {
        return trim_trailing_slashes(configured);
    }
    let settings_trimmed = settings_base_url.trim();
    if !settings_trimmed.is_empty() {
        return trim_trailing_slashes(settings_trimmed);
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
        return trim_trailing_slashes(&format!("{protocol}://{h}"));
    }
    if let Some(origin) = request_origin {
        return trim_trailing_slashes(origin);
    }
    "http://localhost:20128".to_string()
}

/// Not-configured redirect target (`route.js:11`).
pub fn not_configured_redirect(origin: &str) -> String {
    format!("{}/login?error=saml_not_configured", trim_trailing_slashes(origin).trim_end_matches('/'))
}

/// Error redirect target (`route.js:25`): error message or
/// `"saml_start_failed"`, URI-encoded.
pub fn error_redirect(origin: &str, message: Option<&str>) -> String {
    let msg = message.filter(|m| !m.is_empty()).unwrap_or("saml_start_failed");
    format!(
        "{}/login?error={}",
        trim_trailing_slashes(origin),
        uri_encode(msg)
    )
}

fn uri_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// `saml_state` cookie options (`route.js:16-22`); `secure` is the
/// already-computed `shouldUseSecureCookie(request)` verdict.
pub fn state_cookie_options(secure: bool) -> Value {
    json!({"httpOnly": true, "secure": secure, "sameSite": "lax", "path": "/", "maxAge": 600})
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (settings DB + SAML IO) stays JS".to_string())
}
