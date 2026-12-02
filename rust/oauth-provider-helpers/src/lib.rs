//! OAuth provider helpers — JWT payload decoding, xAI endpoint
//! validation, and Codex account-info extraction.
//!
//! Real-Rust port of the five ported exports of 9router
//! `src/lib/oauth/providerHelpers.js`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the JS wrapper at
//! `js/9router/src/lib/oauth/providerHelpers.js`.
//!
//! Semantics, mirroring the recorded JS original:
//! - JWTs are `header.payload.signature`; only the payload segment is
//!   decoded — base64url→base64, Node-`Buffer.from(…, "base64")` lenient
//!   decode (alphabet filtering, missing-padding tolerance), UTF-8
//!   (lossy, like `Buffer#toString("utf8")`), then strict JSON.
//! - [`decode_jwt_payload`] returns `None` where JS returns `null`
//!   (non-string/empty token, wrong segment count, bad base64/JSON);
//!   a successfully parsed payload is returned verbatim as `Value`
//!   (arbitrary JSON — a genuine JSON boundary).
//! - [`decode_xai_id_token_email`] /
//!   [`extract_email_from_access_token`] return `None` where JS returns
//!   `undefined`: non-string/empty input, undecodable token, or no
//!   truthy `email`/`preferred_username`/`sub` claim. Claims are
//!   returned verbatim (`Value`) — JS `||` does not stringify.
//! - [`extract_codex_account_info`] returns a
//!   [`CodexAccountInfo`]; `email` is `payload.email` **verbatim** (no
//!   fallback, falsy values kept), while `chatgptAccountId` /
//!   `chatgptPlanType` are `||`-chains
//!   (`chatgpt.chatgpt_account_id || payload.account_id`,
//!   `chatgpt.chatgpt_plan_type || payload.plan_type`) over
//!   `payload["https://api.openai.com/auth"] || {}`.
//! - [`validate_xai_o_auth_endpoint`] trims (JS `trim` set, incl.
//!   U+FEFF), requires a parseable absolute URL with `https:` scheme
//!   and host `x.ai` or `*.x.ai`; errors are the same message strings
//!   the JS original threw.
//!
//! The JS original's `fetchKiroProfileArn` stays JS-only (needs
//! `fetch`); `BASE64_BLOCK_SIZE` remains a JS export.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (136 cases) through the typed
//! API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`&str` inputs.** JS `String(x || "")` / `typeof` checks coerce or
//!   reject non-strings (numbers, arrays → `[object Object]`/joins,
//!   objects, booleans). The typed API takes already-stringified
//!   `&str`; `tests/recorded.rs` reproduces the plain-JSON subset of
//!   that coercion. Non-string JS inputs that produce `undefined`/`null`
//!   results map to `None` in the harness.
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, …) are
//!   a rust-anything wire-encoding artifact; cases containing them are
//!   skipped and counted.
//! - **`undefined` vs absent.** JS returns `undefined` for the
//!   email/sub helpers and emits `undefined`-valued fields on
//!   `extractCodexAccountInfo`; `None`/omitted fields model that —
//!   identical under `JSON.stringify`.
//! - **JSON parser.** `serde_json` vs V8 `JSON.parse` can diverge on
//!   exotic inputs (lone-surrogate escapes, duplicate-key order is
//!   preserved by `preserve_order`); such cases are skipped when they
//!   surface in the corpus.
//!
//! ## Transition artifacts
//!
//! `src/{js,port,wire}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/src/lib/oauth/providerHelpers.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value};

/// `BASE64_BLOCK_SIZE` — kept for parity with the JS module export.
pub const BASE64_BLOCK_SIZE: usize = 4;

/// JS `String.prototype.trim` — WhiteSpace + LineTerminator. Unlike
/// Rust's `char::is_whitespace`, JS trims U+FEFF and does NOT trim
/// U+0085.
fn is_js_trim(c: char) -> bool {
    matches!(
        c,
        '\u{0009}' | '\u{000B}' | '\u{000C}' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    ) || c.is_whitespace() && !matches!(c, '\u{0085}')
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_trim)
}

/// JS truthiness on plain JSON.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj.key` / `obj?.key` — objects only; primitives yield `undefined`.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// Node's `Buffer.from(str, "base64")` is lenient: it ignores characters
/// outside the alphabet and tolerates missing padding.
fn b64_decode_lenient(input: &str) -> Option<Vec<u8>> {
    let filtered: String = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    // '=' padding is stripped then re-added below.
    let body: String = filtered.chars().filter(|c| *c != '=').collect();
    let pad = (BASE64_BLOCK_SIZE - (body.len() % BASE64_BLOCK_SIZE)) % BASE64_BLOCK_SIZE;
    let padded = format!("{body}{}", "=".repeat(pad));
    STANDARD.decode(padded.as_bytes()).ok()
}

/// Decode a JWT's payload segment to a `Value`; `None` where the JS
/// original's try/catch yields `null`/`undefined`.
fn decode_jwt_payload_value(token: &str) -> Option<Value> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let b64 = parts[1].replace('-', "+").replace('_', "/");
    let bytes = b64_decode_lenient(&b64)?;
    // `Buffer.toString("utf8")` is lossy on invalid sequences —
    // `from_utf8_lossy` matches.
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str::<Value>(&text).ok()
}

/// `payload.email || payload.preferred_username || payload.sub ||
/// undefined` — first truthy claim, verbatim.
fn email_or_sub(payload: &Value) -> Option<Value> {
    for key in ["email", "preferred_username", "sub"] {
        if let Some(v) = prop(payload, key)
            && js_truthy(v)
        {
            return Some(v.clone());
        }
    }
    None
}

/// Decode a JWT and return its payload claims object.
///
/// Port of `decodeJwtPayload`
/// (`src/lib/oauth/providerHelpers.js`). `jwt` is the raw token string;
/// `None` models the JS `null` return (non-string/empty input, wrong
/// segment count, undecodable payload).
pub fn decode_jwt_payload(jwt: &str) -> Option<Value> {
    if jwt.is_empty() {
        return None;
    }
    decode_jwt_payload_value(jwt)
}

/// Extract the email-ish claim (`email || preferred_username || sub`)
/// from an xAI ID token.
///
/// Port of `decodeXaiIdTokenEmail`
/// (`src/lib/oauth/providerHelpers.js`). `None` models JS `undefined`.
pub fn decode_xai_id_token_email(id_token: &str) -> Option<Value> {
    if id_token.is_empty() {
        return None;
    }
    let payload = decode_jwt_payload_value(id_token)?;
    email_or_sub(&payload)
}

/// Extract the email-ish claim from an OAuth access token.
///
/// Port of `extractEmailFromAccessToken`
/// (`src/lib/oauth/providerHelpers.js`). `None` models JS `undefined`;
/// a decoded-but-falsy payload (`0`, `""`, `false`, `null`) also yields
/// `None`, matching `if (!payload) return undefined`.
pub fn extract_email_from_access_token(access_token: &str) -> Option<Value> {
    let payload = decode_jwt_payload(access_token)?;
    if !js_truthy(&payload) {
        return None;
    }
    email_or_sub(&payload)
}

/// Codex account claims extracted from an ID-token payload — the
/// `{email, chatgptAccountId, chatgptPlanType}` object the JS original
/// returns (`{}` when the payload is missing/falsy).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodexAccountInfo {
    /// `payload.email` verbatim — `None` = JS `undefined`.
    pub email: Option<Value>,
    /// `chatgpt.chatgpt_account_id || payload.account_id`.
    pub chatgpt_account_id: Option<Value>,
    /// `chatgpt.chatgpt_plan_type || payload.plan_type`.
    pub chatgpt_plan_type: Option<Value>,
}

impl CodexAccountInfo {
    /// The JS-shaped object; `None` fields (JS `undefined`) are omitted,
    /// matching `JSON.stringify`.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        if let Some(v) = &self.email {
            m.insert("email".into(), v.clone());
        }
        if let Some(v) = &self.chatgpt_account_id {
            m.insert("chatgptAccountId".into(), v.clone());
        }
        if let Some(v) = &self.chatgpt_plan_type {
            m.insert("chatgptPlanType".into(), v.clone());
        }
        Value::Object(m)
    }
}

/// Extract Codex account info from an ID token.
///
/// Port of `extractCodexAccountInfo`
/// (`src/lib/oauth/providerHelpers.js`). Returns the default (all
/// `None`) info where JS returns `{}`.
pub fn extract_codex_account_info(id_token: &str) -> CodexAccountInfo {
    let Some(payload) = decode_jwt_payload(id_token) else {
        return CodexAccountInfo::default();
    };
    if !js_truthy(&payload) {
        return CodexAccountInfo::default();
    }
    // `payload["https://api.openai.com/auth"] || {}` — truthy check;
    // non-object truthy values yield no props, like JS boxed reads.
    let chatgpt = prop(&payload, "https://api.openai.com/auth")
        .filter(|v| js_truthy(v))
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));

    // `chatgpt.chatgpt_account_id || payload.account_id`
    let chatgpt_account_id = [prop(&chatgpt, "chatgpt_account_id"), prop(&payload, "account_id")]
        .into_iter()
        .flatten()
        .find(|v| js_truthy(v))
        .cloned();
    // `chatgpt.chatgpt_plan_type || payload.plan_type`
    let chatgpt_plan_type = [prop(&chatgpt, "chatgpt_plan_type"), prop(&payload, "plan_type")]
        .into_iter()
        .flatten()
        .find(|v| js_truthy(v))
        .cloned();

    CodexAccountInfo {
        // `email: payload.email` — verbatim, no `||` fallback.
        email: prop(&payload, "email").cloned(),
        chatgpt_account_id,
        chatgpt_plan_type,
    }
}

/// Validate an xAI OAuth discovery endpoint URL.
///
/// Port of `validateXaiOAuthEndpoint`
/// (`src/lib/oauth/providerHelpers.js`). `raw_url` is the already
/// stringified input (JS `String(rawUrl || "")`); `field` is the
/// already stringified field name interpolated into error messages.
/// Returns the trimmed URL on success; errors carry the same message
/// text the JS original threw.
pub fn validate_xai_o_auth_endpoint(raw_url: &str, field: &str) -> Result<String, String> {
    let value = js_trim(raw_url).to_string();
    if value.is_empty() {
        return Err(format!("xai discovery {field} is empty"));
    }
    let parsed = match url::Url::parse(&value) {
        Ok(u) => u,
        Err(_) => {
            return Err(format!("xai discovery {field} is invalid: Invalid URL"));
        }
    };
    if parsed.scheme() != "https" {
        return Err(format!("xai discovery {field} must use https: {value}"));
    }
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    let host = js_trim(&host).to_string();
    if host != "x.ai" && !host.ends_with(".x.ai") {
        return Err(format!(
            "xai discovery {field} host {host} is not on x.ai"
        ));
    }
    Ok(value)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
