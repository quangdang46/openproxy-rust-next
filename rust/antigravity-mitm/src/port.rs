//! Pure cores ported from
//! `src/app/api/cli-tools/antigravity-mitm/route.js`
//! (`normalizeMitmRouterBaseUrlInput`, sudo/privilege verdicts,
//! GET status shaping, POST/PATCH error bodies); MITM manager,
//! settings DB and process probes stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `DEFAULT_MITM_ROUTER_BASE` (`route.js:19`).
pub const DEFAULT_MITM_ROUTER_BASE: &str = "http://localhost:20128";

fn truthy_str(s: Option<&str>) -> bool {
    matches!(s, Some(v) if !v.is_empty())
}

/// `normalizeMitmRouterBaseUrlInput` (`route.js:21-36`):
/// null/blank → default; trims + strips trailing slashes; must
/// parse as URL with http:/https: protocol. Returns the trimmed
/// input verbatim (JS returns `t`, not a re-serialised URL).
pub fn normalize_router_base_url(input: Option<&str>) -> Result<String, String> {
    let raw = input.unwrap_or("");
    if raw.trim().is_empty() {
        return Ok(DEFAULT_MITM_ROUTER_BASE.to_string());
    }
    let t = raw.trim().trim_end_matches('/');
    let (scheme, rest) = match t.split_once("://") {
        Some((s, r)) => (s, r),
        None => return Err("Invalid MITM router URL".to_string()),
    };
    if scheme != "http" && scheme != "https" {
        return Err("MITM router URL must use http or https".to_string());
    }
    if rest.is_empty() {
        return Err("Invalid MITM router URL".to_string());
    }
    Ok(t.to_string())
}

/// `getPassword` (`route.js:40-42`): provided || cached || null.
pub fn resolve_password<'a>(provided: Option<&'a str>, cached: Option<&'a str>) -> Option<&'a str> {
    if truthy_str(provided) { provided } else if truthy_str(cached) { cached } else { None }
}

/// `requiresSudoPassword` (`route.js:44-46`):
/// `!isWin && !pwd && isSudoPasswordRequired()` — probes passed in.
pub fn requires_sudo_password(is_win: bool, pwd: Option<&str>, sudo_required: bool) -> bool {
    !is_win && !truthy_str(pwd) && sudo_required
}

/// `checkPrivilege` (`route.js:60-65`) over explicit probe verdicts.
pub fn check_privilege(is_admin: bool, is_win: bool, sudo_required: bool, pwd: Option<&str>) -> bool {
    if is_admin { return true; }
    if is_win { return false; }
    if !sudo_required { return true; }
    truthy_str(pwd)
}

/// GET status body (`route.js:73-86`).
pub fn status_body(
    running: bool,
    pid: Option<i64>,
    cert_exists: bool,
    cert_trusted: bool,
    dns_status: &Value,
    has_cached_password: bool,
    is_win: bool,
    needs_sudo_password: bool,
    is_admin: bool,
    settings_router_base: Option<&str>,
) -> Value {
    let base = settings_router_base.filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| DEFAULT_MITM_ROUTER_BASE.to_string());
    json!({
        "running": running,
        "pid": pid.map(|p| json!(p)).unwrap_or(Value::Null),
        "certExists": cert_exists,
        "certTrusted": cert_trusted,
        "dnsStatus": if dns_status.is_object() { dns_status.clone() } else { json!({}) },
        "hasCachedPassword": has_cached_password,
        "isWin": is_win,
        "needsSudoPassword": needs_sudo_password,
        "isAdmin": is_admin,
        "mitmRouterBaseUrl": base,
    })
}

/// GET catch body (`route.js:89`).
pub fn fetch_error_body() -> (u16, Value) {
    (500, json!({"error": "Failed to get MITM status"}))
}

/// POST missing-field error (`route.js:99-104`).
pub fn missing_field_body(has_api_key: bool) -> (u16, Value) {
    let error = if !has_api_key { "Missing apiKey" } else { "Missing sudoPassword" };
    (400, json!({"error": error}))
}

/// POST/PATCH privilege error (`route.js:106-111,174-179`).
pub fn privilege_error_body(is_win: bool, action: &str) -> (u16, Value) {
    let error = match (is_win, action) {
        (true, _) => "Administrator required \u{2014} restart 9Router as Administrator",
        (false, "start") => "Root or sudo password required to start MITM",
        (false, _) => "Root or sudo password required to modify DNS",
    };
    (403, json!({"error": error}))
}

/// PATCH validation (`route.js:168-192`): rejection or accepted action.
pub fn patch_verdict(tool: Option<&str>, action: Option<&str>) -> Result<String, (u16, Value)> {
    let tool = tool.filter(|s| !s.is_empty());
    let action = action.filter(|s| !s.is_empty());
    if tool.is_none() || action.is_none() {
        return Err((400, json!({"error": "tool and action required"})));
    }
    match action.unwrap() {
        "enable" | "disable" | "trust-cert" => Ok(action.unwrap().to_string()),
        _ => Err((400, json!({"error": "action must be enable, disable, or trust-cert"}))),
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (MITM manager IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (MITM manager IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: DELETE route handler (MITM manager IO) stays JS".to_string())
}

/// PATCH handler — IO; stays JS.
pub async fn patch(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: PATCH route handler (MITM manager IO) stays JS".to_string())
}
