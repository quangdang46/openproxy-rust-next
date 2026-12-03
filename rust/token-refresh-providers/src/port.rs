//! The Rust port of `open-sse/services/tokenRefresh/`.
//!
//! Ported: `classifyOAuthRefreshError` (pure sync), `refreshZedToken`
//! (sync, always `null`). Everything else stays JS-side (`js_only` in
//! rust-anything.json): `dedupRefresh` (callback param + module Map state)
//! and every `refresh*Token` provider call (async `fetch`/`proxyAwareFetch`
//! network IO, dynamic imports, module singletons, `Date.now`, `AbortSignal`
//! timeouts). The async stubs below return `Err("js_only: …")`; `index.cjs`
//! re-exports the JS originals for those names.
//!
//! `classifyOAuthRefreshError` parses `errorText` with `serde_json`; V8
//! `JSON.parse` edge cases (lone `\uXXXX` surrogates, f64-overflow
//! literals) can diverge — flagged for the orchestrator.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// ---- JS-semantics helpers (same conventions as rust/token-refresh) -----------

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

/// JS `typeof` for the marker-carrying wire values.
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if crate::js::string_units(v).is_some() {
                "string"
            } else if crate::js::as_number(v).is_some() {
                "number"
            } else if v
                .as_object()
                .is_some_and(|o| o.len() == 1 && o.contains_key("$bigint"))
            {
                "bigint"
            } else if is_undef(v) {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

/// JS truthiness for wire values (marker-aware).
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => crate::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => v
            .as_object()
            .and_then(|o| o.get("$bigint"))
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => crate::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// `obj.key` read that never throws: nullish/primitive → miss (JS boxes
/// primitives). Own-key lookup only — fixed field names never collide with
/// `Object.prototype` members here.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `String(v)` for the template literal `` `${code} ${description}` ``:
/// strings as-is, numbers via JS `Number::toString`, `null` → `"null"`,
/// booleans → `"true"`/`"false"`, arrays → `Array#toString` (`,`-join,
/// nullish elements → `""`), other objects → `"[object Object]"`.
fn js_to_string(v: &Value) -> String {
    if let Some(units) = crate::js::string_units(v) {
        return String::from_utf16_lossy(&units);
    }
    if let Some(n) = crate::js::as_number(v) {
        return crate::js::number_to_string(n);
    }
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => {
            if *b {
                "true".into()
            } else {
                "false".into()
            }
        }
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() || is_undef(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(b) = o.get("$bigint").and_then(|b| b.as_str()) {
                    return b.to_string();
                }
                if o.contains_key("$undefined") {
                    return "undefined".into();
                }
            }
            "[object Object]".into()
        }
    }
}

/// `a || b || … || fallback` — first JS-truthy candidate, else `fallback`.
fn or_chain(cands: &[&Value], fallback: &Value) -> Value {
    for c in cands {
        if js_truthy(c) {
            return (*c).clone();
        }
    }
    fallback.clone()
}

fn js_only(name: &str) -> Result<Value, String> {
    Err(format!("js_only: {name} stays in JS (network/async IO)"))
}

// ---- classifyOAuthRefreshError -----------------------------------------------

/// Port of `classifyOAuthRefreshError` (`providers.js:236`).
///
/// `errorText = ""`, `status = 0` defaults are applied JS-side for
/// `undefined`; `null` reaches here as `None` too (both are falsy on every
/// path that uses them — the only observable difference would be
/// `status: null` in the result, which the `Option<f64>` signature cannot
/// express; recorded cases do not cover it).
pub fn classify_o_auth_refresh_error(
    error_text: Option<String>,
    status: Option<f64>,
) -> Result<Value, String> {
    // `errorText ? JSON.parse(errorText) : null` inside try/catch.
    let parsed = match &error_text {
        Some(t) if !t.is_empty() => serde_json::from_str::<Value>(t).unwrap_or(Value::Null),
        _ => Value::Null,
    };

    let undef = crate::js::undefined();
    let error = safe_prop(&parsed, "error");
    // `parsed?.error?.code` — `.code` only exists on object receivers.
    let error_code = error.and_then(|e| safe_prop(e, "code"));
    let p_error_code = safe_prop(&parsed, "error_code");
    let empty = Value::String(String::new());

    let code = or_chain(
        &[
            error_code.unwrap_or(&undef),
            error.unwrap_or(&undef),
            p_error_code.unwrap_or(&undef),
            &empty,
        ],
        &empty,
    );

    // `parsed?.error_description || parsed?.message || errorText || ""`.
    let error_text_v = error_text
        .map(Value::String)
        .unwrap_or_else(crate::js::undefined);
    let description = or_chain(
        &[
            safe_prop(&parsed, "error_description").unwrap_or(&undef),
            safe_prop(&parsed, "message").unwrap_or(&undef),
            &error_text_v,
            &empty,
        ],
        &empty,
    );

    let combined = format!("{} {}", js_to_string(&code), js_to_string(&description)).to_lowercase();
    let permanent = [
        "refresh_token_expired",
        "refresh_token_reused",
        "refresh_token_invalidated",
        "invalid_grant",
    ]
    .iter()
    .any(|m| combined.contains(m));

    let mut out = Map::new();
    out.insert(
        "status".into(),
        status
            .map(crate::js::number)
            .unwrap_or_else(|| crate::js::number(0.0)),
    );
    out.insert("code".into(), code);
    out.insert("description".into(), description);
    out.insert("permanent".into(), Value::Bool(permanent));
    Ok(Value::Object(out))
}

// ---- refreshZedToken ------------------------------------------------------------

/// Port of `refreshZedToken` (`providers.js:693`) — always `null`.
pub fn refresh_zed_token() -> Result<Value, String> {
    Ok(Value::Null)
}

// ---- js_only stubs (see rust-anything.json) -------------------------------------


















/// Port of `refreshXaiToken` (`open-sse/services/tokenRefresh/providers.js:8`).
pub async fn refresh_xai_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshXaiToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshAccessToken` (`open-sse/services/tokenRefresh/providers.js:85`).
pub async fn refresh_access_token(
    provider: serde_json::Value,
    refresh_token: serde_json::Value,
    credentials: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&provider, &refresh_token, &credentials, &log);
    unimplemented!("port `refreshAccessToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshKimiToken` (`open-sse/services/tokenRefresh/providers.js:146`).
pub async fn refresh_kimi_token(
    refresh_token: serde_json::Value,
    credentials: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &credentials, &log);
    unimplemented!("port `refreshKimiToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshClineToken` (`open-sse/services/tokenRefresh/providers.js:150`).
pub async fn refresh_cline_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshClineToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshClaudeOAuthToken` (`open-sse/services/tokenRefresh/providers.js:198`).
pub async fn refresh_claude_o_auth_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!(
        "port `refreshClaudeOAuthToken` from open-sse/services/tokenRefresh/providers.js"
    )
}
/// Port of `refreshGoogleToken` (`open-sse/services/tokenRefresh/providers.js:202`).
pub async fn refresh_google_token(
    refresh_token: serde_json::Value,
    client_id: serde_json::Value,
    client_secret: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &client_id, &client_secret, &log);
    unimplemented!("port `refreshGoogleToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshCodexToken` (`open-sse/services/tokenRefresh/providers.js:257`).
pub async fn refresh_codex_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshCodexToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshKiroToken` (`open-sse/services/tokenRefresh/providers.js:326`).
pub async fn refresh_kiro_token(
    refresh_token: serde_json::Value,
    provider_specific_data: serde_json::Value,
    log: serde_json::Value,
    proxy_options: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (
        &refresh_token,
        &provider_specific_data,
        &log,
        &proxy_options,
    );
    unimplemented!("port `refreshKiroToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshIflowToken` (`open-sse/services/tokenRefresh/providers.js:459`).
pub async fn refresh_iflow_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshIflowToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshGitHubToken` (`open-sse/services/tokenRefresh/providers.js:464`).
pub async fn refresh_git_hub_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshGitHubToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshCopilotToken` (`open-sse/services/tokenRefresh/providers.js:468`).
pub async fn refresh_copilot_token(
    github_access_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&github_access_token, &log);
    unimplemented!("port `refreshCopilotToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshCodebuddyToken` (`open-sse/services/tokenRefresh/providers.js:515`).
pub async fn refresh_codebuddy_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshCodebuddyToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshCodebuddyIntlToken` (`open-sse/services/tokenRefresh/providers.js:566`).
pub async fn refresh_codebuddy_intl_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!(
        "port `refreshCodebuddyIntlToken` from open-sse/services/tokenRefresh/providers.js"
    )
}
/// Port of `refreshTraeToken` (`open-sse/services/tokenRefresh/providers.js:619`).
pub async fn refresh_trae_token(
    refresh_token: serde_json::Value,
    credentials: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &credentials, &log);
    unimplemented!("port `refreshTraeToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshWindsurfToken` (`open-sse/services/tokenRefresh/providers.js:701`).
pub async fn refresh_windsurf_token(
    credentials: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&credentials, &log);
    unimplemented!("port `refreshWindsurfToken` from open-sse/services/tokenRefresh/providers.js")
}
/// Port of `refreshMiniMaxCodeToken` (`open-sse/services/tokenRefresh/providers.js:722`).
pub async fn refresh_mini_max_code_token(
    provider: serde_json::Value,
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&provider, &refresh_token, &log);
    unimplemented!(
        "port `refreshMiniMaxCodeToken` from open-sse/services/tokenRefresh/providers.js"
    )
}
/// Port of `refreshNousToken` (`open-sse/services/tokenRefresh/providers.js:772`).
pub async fn refresh_nous_token(
    refresh_token: serde_json::Value,
    log: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&refresh_token, &log);
    unimplemented!("port `refreshNousToken` from open-sse/services/tokenRefresh/providers.js")
}
