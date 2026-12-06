//! The Rust port of `open-sse/utils/proxyFetch.js`.
//!
//! Only `isStaleSocketError` is ported. `getDirectDispatcher`,
//! `getFreshRetryDispatcher`, `resetDirectDispatchersForTests`,
//! `proxyAwareFetch` and the default `patchedFetch` export stay JS-side
//! (`js_only` in `rust-anything.json`): they build/cache undici `Agent`
//! dispatchers, patch global fetch, and do network IO — none of which can
//! cross the bridge.
//!
//! `isStaleSocketError` reads `error.name`/`error.code`/`error.cause.code`/
//! `error.message`/`error.cause.message` and consults the constant tables in
//! `open-sse/config/runtimeConfig.js` (`STALE_SOCKET_ERROR_CODES`,
//! `NON_STALE_SOCKET_ERROR_CODES`, `STALE_SOCKET_ERROR_SUBSTRINGS`) plus the
//! file-local `TLS_CERT_ERRORS`. Those tables are `const` exports — the
//! config crate only bridges functions, so the literals are inlined here with
//! their source lines cited; they are frozen data, not logic.

#![forbid(unsafe_code)]

use serde_json::Value;

// open-sse/config/runtimeConfig.js:87-92
const STALE_SOCKET_ERROR_CODES: [&str; 4] = [
    "UND_ERR_SOCKET",
    "ECONNRESET",
    "EPIPE",
    "UND_ERR_HEADERS_TIMEOUT",
];
// open-sse/config/runtimeConfig.js:94-103
const NON_STALE_SOCKET_ERROR_CODES: [&str; 7] = [
    "ENOTFOUND",
    "EAI_AGAIN",
    "ECONNREFUSED",
    "EHOSTUNREACH",
    "ENETUNREACH",
    "UND_ERR_CONNECT_TIMEOUT",
    "UND_ERR_INVALID_ARG",
];
// open-sse/config/runtimeConfig.js:106-109
const STALE_SOCKET_ERROR_SUBSTRINGS: [&str; 2] = ["other side closed", "socket hang up"];
// open-sse/utils/proxyFetch.js:140-149
const TLS_CERT_ERRORS: [&str; 7] = [
    "SELF_SIGNED_CERT_IN_CHAIN",
    "DEPTH_ZERO_SELF_SIGNED_CERT",
    "UNABLE_TO_VERIFY_LEAF_SIGNATURE",
    "UNABLE_TO_GET_ISSUER_CERT",
    "UNABLE_TO_GET_ISSUER_CERT_LOCALLY",
    "CERT_HAS_EXPIRED",
    "ERR_TLS_CERT_ALTNAME_INVALID",
];

/// JS truthiness for the wire values this function can see.
fn js_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().is_none_or(|f| f == 0.0 || f.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Object(o) if o.len() == 1 => {
            // {"$num": "NaN"|"-0"|...} and {"$bigint": "0"} markers.
            if let Some(n) = o.get("$num").and_then(|x| x.as_str()) {
                matches!(n, "NaN" | "-0") || n.parse::<f64>().is_ok_and(|f| f == 0.0)
            } else if let Some(b) = o.get("$bigint").and_then(|x| x.as_str()) {
                b == "0"
            } else {
                js_bridge::js::is_undefined(v)
            }
        }
        _ => js_bridge::js::is_undefined(v),
    }
}

/// `err?.key` — property read on the wire value; primitives yield `undefined`.
fn js_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Null | Value::String(_) | Value::Number(_) | Value::Bool(_) => None,
        _ if js_bridge::js::is_undefined(v) => None,
        Value::Array(_) | Value::Object(_) => v.get(key),
    }
}

/// `a || b` for optional-chained property reads: first truthy wins.
fn js_or<'a>(a: Option<&'a Value>, b: Option<&'a Value>) -> Option<&'a Value> {
    match a {
        Some(v) if !js_falsy(v) => Some(v),
        _ => b,
    }
}

/// The string a `Set` member must equal — only real JS strings match
/// (`Set.has(5)` is false even when a "5" is in the set).
fn as_js_string(v: Option<&Value>) -> Option<String> {
    let v = v?;
    if let Some(units) = js_bridge::js::string_units(v) {
        return Some(js_bridge::utf16::slice(&units, 0, units.len()));
    }
    v.as_str().map(str::to_string)
}

/// Template-literal ToString for `error?.message || ""` positions.
fn js_message_string(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(v) if js_falsy(v) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(_) => "[object Object]".to_string(),
    }
}

/// `err?.cause?.code || err?.code` (`proxyFetch.js:151-153`).
fn error_code(err: &Value) -> Option<String> {
    let cause = js_get(err, "cause");
    let cause_code = cause.and_then(|c| js_get(c, "code"));
    let own_code = js_get(err, "code");
    as_js_string(js_or(cause_code, own_code))
}

/// `isTlsCertError` (`proxyFetch.js:151-154`).
fn is_tls_cert_error(err: &Value) -> bool {
    error_code(err).is_some_and(|c| TLS_CERT_ERRORS.contains(&c.as_str()))
}

/// Port of `isStaleSocketError` (`open-sse/utils/proxyFetch.js:29`).
pub fn is_stale_socket_error(error: serde_json::Value) -> Result<serde_json::Value, String> {
    // `if (!error || error.name === "AbortError" || isTlsCertError(error)) return false;`
    if js_falsy(&error) {
        return Ok(Value::Bool(false));
    }
    if as_js_string(js_get(&error, "name")).as_deref() == Some("AbortError") {
        return Ok(Value::Bool(false));
    }
    if is_tls_cert_error(&error) {
        return Ok(Value::Bool(false));
    }
    // `const code = error?.cause?.code || error?.code || "";`
    let code = error_code(&error).unwrap_or_default();
    if NON_STALE_SOCKET_ERROR_CODES.contains(&code.as_str()) {
        return Ok(Value::Bool(false));
    }
    if STALE_SOCKET_ERROR_CODES.contains(&code.as_str()) {
        return Ok(Value::Bool(true));
    }
    // `const msg = `${error?.message || ""} ${error?.cause?.message || ""}`.toLowerCase();`
    // `x || ""` inside the template: a falsy message contributes "" —
    // `js_message_string` already maps falsy/missing to "".
    let own_msg = js_message_string(js_get(&error, "message"));
    let cause_msg = js_get(&error, "cause")
        .and_then(|c| js_get(c, "message"))
        .map(|m| js_message_string(Some(m)))
        .unwrap_or_default();
    let msg = format!("{} {}", own_msg, cause_msg).to_lowercase();
    Ok(Value::Bool(
        STALE_SOCKET_ERROR_SUBSTRINGS
            .iter()
            .any(|sub| msg.contains(sub)),
    ))
}
