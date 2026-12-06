//! The Rust port of `src/lib/oauth/services/`.
//!
//! Ported: `buildKimchiAuthUrl`, `validateOAuthEndpoint`, `decodeIdTokenEmail`.
//! js_only (see `rust-anything.json`): `generateState` (crypto.randomBytes —
//! CSPRNG, nondeterministic), `getResolvedSession` (module-level `sessions`
//! Map owned by the JS-only `KimchiService`), `discoverEndpoints` (fetch +
//! module-level `cachedDiscovery`), and every service class (all methods are
//! async fetch/open/spinner flows or class state — see the `classes` note in
//! `rust-anything.json`).

#![forbid(unsafe_code)]

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

const BASE64_BLOCK_SIZE: usize = 4;

/// `KIMCHI_CONFIG.webAppUrl` — `PROVIDER_OAUTH["kimchi"].webAppUrl` from
/// `open-sse/providers/registry/kimchi.js:43` via
/// `src/lib/oauth/constants/oauth.js:124` (`KIMCHI_CONFIG = {...PROVIDER_OAUTH["kimchi"]}`).
const KIMCHI_WEB_APP_URL: &str = "https://app.kimchi.dev";

fn undef() -> Value {
    js_bridge::js::undefined()
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => {
            if is_undef(v) {
                false
            } else if let Some(n) = js_bridge::js::as_number(v) {
                // `{"$num": ...}` markers are JS numbers.
                n != 0.0 && !n.is_nan()
            } else {
                true
            }
        }
    }
}

/// JS `ToString` for the values `URLSearchParams`/template literals see.
/// `undefined` → "undefined", `null` → "null", objects → "[object Object]",
/// arrays join with "," (null/undefined elements become "").
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            // `{"$num": ...}` markers are JS numbers; `{"$utf16": ...}` are JS strings.
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_bridge::js::number_to_string(n);
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return String::from_utf16_lossy(&units);
            }
            let _ = o;
            "[object Object]".to_string()
        }
    }
}

/// JS `String(x || "")` — the `rawUrl || ""` guard in `validateOAuthEndpoint`.
fn js_string(v: &Value) -> String {
    if !js_truthy(v) {
        return String::new();
    }
    js_to_string(v)
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

/// Node's `Buffer.from(str, "base64")` is lenient: it ignores characters
/// outside the alphabet and tolerates missing padding (same helper shape as
/// `rust/oauth-provider-helpers`, which ports the identical
/// `decodeXaiIdTokenEmail`).
fn b64_decode_lenient(input: &str) -> Option<Vec<u8>> {
    let filtered: String = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    let body: String = filtered.chars().filter(|c| *c != '=').collect();
    let pad = (BASE64_BLOCK_SIZE - (body.len() % BASE64_BLOCK_SIZE)) % BASE64_BLOCK_SIZE;
    let padded = format!("{body}{}", "=".repeat(pad));
    STANDARD.decode(padded.as_bytes()).ok()
}

/// Shared JWT payload decode: `idToken.split(".")` must give exactly 3 parts,
/// part[1] is base64url→base64 decoded and JSON.parsed. `None` where JS hits
/// the `catch`/early-return paths.
fn decode_jwt_payload(id_token: &Value) -> Option<Value> {
    let s = id_token.as_str()?;
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let b64 = parts[1].replace('-', "+").replace('_', "/");
    let bytes = b64_decode_lenient(&b64)?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str::<Value>(&text).ok()
}

/// `application/x-www-form-urlencoded` percent-encode, as
/// `URLSearchParams.prototype.toString` produces: ASCII alphanumerics and
/// `*`, `-`, `.`, `_` pass through, space becomes `+`, everything else is
/// UTF-8 percent-encoded (lone surrogates arrive as U+FFFD via the lossy
/// decode in `js_to_string`/`string_units`).
fn urlencoded(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Port of `buildKimchiAuthUrl` (`src/lib/oauth/services/kimchi.js:19`).
pub fn build_kimchi_auth_url(
    callback_url: serde_json::Value,
    state: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // `new URLSearchParams({ callback: callbackUrl, state })` then
    // `${KIMCHI_CONFIG.webAppUrl}/cli-auth?${params.toString()}`.
    let callback = js_to_string(&callback_url);
    let state_s = js_to_string(&state);
    Ok(Value::String(format!(
        "{KIMCHI_WEB_APP_URL}/cli-auth?callback={}&state={}",
        urlencoded(&callback),
        urlencoded(&state_s)
    )))
}

/// Port of `validateOAuthEndpoint` (`src/lib/oauth/services/xai.js:26`).
pub fn validate_o_auth_endpoint(
    raw_url: serde_json::Value,
    field: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let value = js_string(&raw_url);
    let value = value.trim().to_string();
    let field_str = js_to_string(&field);
    if value.is_empty() {
        return Err(format!("xai discovery {field_str} is empty"));
    }

    let parsed = match url::Url::parse(&value) {
        Ok(u) => u,
        Err(_) => {
            // Node `new URL` throws `TypeError: Invalid URL`; `.message` is
            // "Invalid URL" (the offending input rides on `err.input`).
            return Err(format!("xai discovery {field_str} is invalid: Invalid URL"));
        }
    };

    if parsed.scheme() != "https" {
        return Err(format!("xai discovery {field_str} must use https: {value}"));
    }

    // `parsed.hostname.toLowerCase().trim()` — the url crate already returns
    // a normalized (lowercased for special schemes) host; keep the explicit
    // calls to mirror the source.
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    let host = host.trim().to_string();
    if host != "x.ai" && !host.ends_with(".x.ai") {
        return Err(format!(
            "xai discovery {field_str} host {host} is not on x.ai"
        ));
    }

    Ok(Value::String(value))
}

/// Port of `decodeIdTokenEmail` (`src/lib/oauth/services/xai.js:82`).
pub fn decode_id_token_email(id_token: serde_json::Value) -> Result<serde_json::Value, String> {
    // `if (!idToken || typeof idToken !== "string") return undefined`
    if !matches!(&id_token, Value::String(s) if !s.is_empty()) {
        return Ok(undef());
    }
    match decode_jwt_payload(&id_token) {
        Some(payload) => {
            // `payload.email || payload.preferred_username || payload.sub || undefined`
            for key in ["email", "preferred_username", "sub"] {
                if let Some(v) = prop(&payload, key)
                    && js_truthy(v)
                {
                    return Ok(v.clone());
                }
            }
            Ok(undef())
        }
        None => Ok(undef()),
    }
}

/// Port of `generateState` (`src/lib/oauth/services/kimchi.js:24`) — js_only:
/// `randomBytes(32).toString("hex")` is a CSPRNG draw the recorder cannot pin.
pub fn generate_state() -> Result<serde_json::Value, String> {
    Err("js_only: generateState uses crypto.randomBytes (CSPRNG) — stays JS".to_string())
}

/// Port of `getResolvedSession` (`src/lib/oauth/services/kimchi.js:30`) —
/// js_only: reads the module-level `sessions` Map that only the JS-side
/// `KimchiService.startLogin`/`result.then` writes.
pub fn get_resolved_session(state: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &state;
    Err("js_only: getResolvedSession reads the JS-side `sessions` module Map".to_string())
}

/// Port of `discoverEndpoints` (`src/lib/oauth/services/xai.js:52`) — js_only:
/// `fetch(XAI_CONFIG.discoveryUrl)` plus the module-level `cachedDiscovery`.
pub async fn discover_endpoints() -> Result<serde_json::Value, String> {
    Err("js_only: discoverEndpoints does fetch() + caches in module state — stays JS".to_string())
}
