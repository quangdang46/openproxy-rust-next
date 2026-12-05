//! Kiro external-IdP OAuth helpers — `src/lib/oauth/kiroExternalIdp.js`.
//!
//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. Reference behavior:
//! `js/9router/src/lib/oauth/kiroExternalIdp.js` (the JS wrapper
//! delegates all four exports here via
//! `rust/kiro-external-idp/index.cjs`).
//!
//! Exports:
//! - [`validate_microsoft_token_endpoint`] — the CLIProxyAPI
//!   `token_endpoint` must be an `https:` URL on one of the three
//!   Microsoft login hosts; returns the normalized URL.
//! - [`normalize_scope`] — OAuth scope string: a single string is
//!   trimmed verbatim; an array's string elements are trimmed,
//!   empties dropped, joined with `" "`.
//! - [`decode_jwt_payload`] — lenient base64url decode of a JWT's
//!   payload segment → `serde_json::Value` (`None` for JS `null`).
//! - [`normalize_kiro_external_idp_auth`] — validate + normalize a
//!   CLIProxyAPI Kiro `external_idp` auth JSON (object or JSON
//!   string) into [`KiroExternalIdpAuth`].
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (48 cases); `tests/unit.rs`
//! covers the domain semantics.
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md):
//! - **Non-string scalars → empty/`None`.** `normalize_string` is
//!   `typeof v === "string" ? v.trim() : ""` — the typed APIs take
//!   `&str`/`Option<&str>`/`Option<&Value>`; numbers, booleans,
//!   objects, arrays and `null` collapse to the same empty result
//!   (the replay harness maps recorded non-string args through
//!   [`ScopeInput`] / `Option`).
//! - **`expires_in`/`expiresIn` uses wall-clock `now`** — same as JS
//!   (`Date.now()`); `expires_at`/`expired`/`expiresAt` explicit
//!   values and the JWT `exp` fallback are deterministic.
//! - **`email` is `Option<Value>` passthrough** — the first truthy of
//!   `input.email` / JWT `email`/`preferred_username`/`upn`/`sub` is
//!   echoed verbatim (any JSON type).
//! - **Wire markers are not honored** (`$undefined`, `$num`, `$utf16`,
//!   …) — plain-JSON semantics only; recorded marker cases are
//!   skipped.
//! - **V8 `Date.parse` is approximated** by [`parse_iso_ms`] (ISO-8601
//!   subset, UTC zones only); exotic date strings that V8 parses but
//!   this doesn't yield `None` → falls through to `expires_in`/default
//!   instead of the explicit date — a known gap carried over from the
//!   scaffold port.
//! - **`new Date(ms)` range** — `ms_to_iso` enforces the ECMAScript
//!   ±8.64e15 ms range and returns the same `RangeError: Invalid time
//!   value` the JS `toISOString` throws.
//!
//! ## Transition artifacts
//!
//! `src/{js,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/src/lib/oauth/kiroExternalIdp.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module (src/napi.rs) retains the scaffold's `unsafe` buffer access,
// so the crate cannot carry `#![forbid(unsafe_code)]` until that
// feature is deleted.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_REGION: &str = "us-east-1";
const DEFAULT_EXPIRES_IN_MS: f64 = 3_600_000.0; // 3600 s

/// Fixed `providerSpecificData` members (JS literals).
pub const AUTH_METHOD_EXTERNAL_IDP: &str = "external_idp";
pub const PROVIDER_CLI_PROXY_API: &str = "CLIProxyAPI";

const MICROSOFT_LOGIN_HOSTS: [&str; 3] = [
    "login.microsoftonline.com",
    "login.microsoft.com",
    "login.windows.net",
];

/// Plain-JSON truthiness (`undefined`/`null` → `None`).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key)
}

/// `String(v)` for plain JSON (used by the `Number(array)` coercion).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// `typeof value === "string" ? value.trim() : ""`.
fn normalize_string(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

/// `a || b` over named props with JS truthiness.
fn first_truthy<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    for k in keys {
        if let Some(p) = prop(v, k)
            && truthy(Some(p))
        {
            return Some(p);
        }
    }
    None
}

fn b64_decode_lenient(input: &str) -> Option<Vec<u8>> {
    let filtered: String = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    let body: String = filtered.chars().filter(|c| *c != '=').collect();
    let pad = (4 - (body.len() % 4)) % 4;
    let padded = format!("{body}{}", "=".repeat(pad));
    STANDARD.decode(padded.as_bytes()).ok()
}

/// Lenient JWT payload decode — `decodeJwtPayload`'s inner half on a
/// `&str` (non-strings → `None`).
fn decode_jwt_payload_str(jwt: &str) -> Option<Value> {
    if jwt.is_empty() {
        return None;
    }
    let parts: Vec<&str> = jwt.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let b64 = parts[1].replace('-', "+").replace('_', "/");
    let bytes = b64_decode_lenient(&b64)?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str::<Value>(&text).ok()
}

/// JS `Number(x)` for the `expires_in`/`exp` coercions.
fn js_number(v: Option<&Value>) -> f64 {
    match v {
        None => 0.0,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Null) => 0.0,
        Some(Value::Array(a)) => {
            let joined = a
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    other => js_to_string(other),
                })
                .collect::<Vec<_>>()
                .join(",");
            let t = joined.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Some(Value::Object(_)) => f64::NAN,
    }
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

/// Days-from-civil → (y, m, d) — Howard Hinnant's algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// ECMAScript Date valid range: ±8.64e15 ms. Outside → Invalid Date.
const MAX_DATE_MS: f64 = 8.64e15;

/// `new Date(ms).toISOString()` → `"YYYY-MM-DDTHH:MM:SS.sssZ"`; `None`
/// when the time value is outside the valid Date range.
fn ms_to_iso(ms: f64) -> Option<String> {
    if !ms.is_finite() || ms.abs() > MAX_DATE_MS {
        return None;
    }
    let ms_i = ms.trunc() as i64;
    let days = ms_i.div_euclid(86_400_000);
    let rem = ms_i.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let hh = rem / 3_600_000;
    let mm = (rem / 60_000) % 60;
    let ss = (rem / 1000) % 60;
    let milli = rem % 1000;
    Some(format!(
        "{y:04}-{mo:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}.{milli:03}Z"
    ))
}

/// `new Date(value)` → ms, for the shapes `resolve_expires_at` sees.
fn date_parse_ms(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        // `new Date(true)` → 1, `new Date(false)` → 0
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => parse_iso_ms(s.trim()),
        _ => None,
    }
}

fn parse_iso_ms(s: &str) -> Option<f64> {
    // Accept "YYYY-MM-DD[THH:MM[:SS[.fff]]][Z|±HH:MM]" and date-only.
    let b = s.as_bytes();
    if b.len() < 10 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    if b[4] != b'-' {
        return None;
    }
    let mo: u32 = s.get(5..7)?.parse().ok()?;
    if b[7] != b'-' {
        return None;
    }
    let d: u32 = s.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    // days from civil (inverse of civil_from_days)
    let y_adj = if mo <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = if mo > 2 { mo - 3 } else { mo + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + (d as i64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let mut ms = days as f64 * 86_400_000.0;
    let rest = &s[10..];
    if rest.is_empty() {
        return Some(ms); // date-only → UTC midnight (JS treats as UTC)
    }
    let t = rest.strip_prefix('T').or_else(|| rest.strip_prefix(' '))?;
    let hb = t.as_bytes();
    if hb.len() < 5 {
        return None;
    }
    let hh: i64 = t.get(0..2)?.parse().ok()?;
    let mm: i64 = t.get(3..5)?.parse().ok()?;
    if hb[2] != b':' || !(0..=23).contains(&hh) || !(0..=59).contains(&mm) {
        return None;
    }
    ms += (hh * 3600 + mm * 60) as f64 * 1000.0;
    let mut idx = 5;
    if idx < t.len() && hb[idx] == b':' {
        let ss: i64 = t.get(idx + 1..idx + 3)?.parse().ok()?;
        if !(0..=59).contains(&ss) {
            return None;
        }
        ms += ss as f64 * 1000.0;
        idx += 3;
        if idx < t.len() && hb[idx] == b'.' {
            let frac_start = idx + 1;
            let frac_end = t[frac_start..]
                .find(|c: char| !c.is_ascii_digit())
                .map(|i| frac_start + i)
                .unwrap_or(t.len());
            let digits = &t[frac_start..frac_end];
            if digits.is_empty() {
                return None;
            }
            let mut frac_ms: f64 = 0.0;
            for (i, ch) in digits.chars().take(3).enumerate() {
                frac_ms += (ch as u32 - '0' as u32) as f64 * 10f64.powi(-(i as i32) - 1);
            }
            ms += frac_ms * 1000.0;
            idx = frac_end;
        }
    }
    if idx == t.len() {
        return None; // no zone → JS treats as LOCAL time; can't know TZ
    }
    let zone = &t[idx..];
    let offset_min: i64 = if zone == "Z" || zone == "z" {
        0
    } else if zone.starts_with('+') || zone.starts_with('-') {
        let sign = if zone.starts_with('-') { -1 } else { 1 };
        let zb = zone.as_bytes();
        if zb.len() < 6 || zb[3] != b':' {
            return None;
        }
        let zh: i64 = zone.get(1..3)?.parse().ok()?;
        let zm: i64 = zone.get(4..6)?.parse().ok()?;
        sign * (zh * 60 + zm)
    } else {
        return None;
    };
    Some(ms - offset_min as f64 * 60_000.0)
}

fn resolve_expires_at(input: &Value) -> Result<String, String> {
    const RANGE_ERR: &str = "RangeError: Invalid time value";
    // `input.expired || input.expires_at || input.expiresAt`
    let explicit = first_truthy(input, &["expired", "expires_at", "expiresAt"]);
    if let Some(v) = explicit
        && let Some(ms) = date_parse_ms(v)
        && ms.is_finite()
        && ms.abs() <= MAX_DATE_MS
        && let Some(iso) = ms_to_iso(ms)
    {
        return Ok(iso);
    }
    // `Number(input.expires_in || input.expiresIn || 0)`
    let expires_in: f64 = first_truthy(input, &["expires_in", "expiresIn"])
        .map(|v| js_number(Some(v)))
        .unwrap_or(0.0);
    if expires_in.is_finite() && expires_in > 0.0 {
        return ms_to_iso(now_ms() + expires_in * 1000.0)
            .map(Ok)
            .unwrap_or_else(|| Err(RANGE_ERR.to_string()));
    }
    // JWT exp fallback.
    let token = first_truthy(input, &["access_token", "accessToken"]).cloned();
    if let Some(tok) = token
        && let Some(payload) = tok.as_str().and_then(decode_jwt_payload_str)
        && let Some(exp) = prop(&payload, "exp")
        && truthy(Some(exp))
    {
        let exp_ms = js_number(Some(exp)) * 1000.0;
        return ms_to_iso(exp_ms)
            .map(Ok)
            .unwrap_or_else(|| Err(RANGE_ERR.to_string()));
    }
    ms_to_iso(now_ms() + DEFAULT_EXPIRES_IN_MS)
        .map(Ok)
        .unwrap_or_else(|| Err(RANGE_ERR.to_string()))
}

// ---- validateMicrosoftTokenEndpoint -------------------------------------------

/// `validateMicrosoftTokenEndpoint(rawEndpoint)` — `rawEndpoint` is
/// `typeof === "string" ? trim : ""` in JS; `None` models
/// `undefined`/non-string → `"token_endpoint is required"`.
///
/// Returns the normalized `Url::to_string()` form, or the JS error
/// string (`"token_endpoint must be a valid URL"` / `"… must use
/// https"` / `"… must be a Microsoft login endpoint"`).
pub fn validate_microsoft_token_endpoint(endpoint: Option<&str>) -> Result<String, String> {
    let token_endpoint = endpoint.unwrap_or("").trim();
    if token_endpoint.is_empty() {
        return Err("token_endpoint is required".to_string());
    }
    let parsed = match url::Url::parse(token_endpoint) {
        Ok(u) => u,
        Err(_) => return Err("token_endpoint must be a valid URL".to_string()),
    };
    if parsed.scheme() != "https" {
        return Err("token_endpoint must use https".to_string());
    }
    let host = parsed.host_str().unwrap_or("").to_lowercase();
    if !MICROSOFT_LOGIN_HOSTS.contains(&host.as_str()) {
        return Err("token_endpoint must be a Microsoft login endpoint".to_string());
    }
    Ok(parsed.to_string())
}

// ---- normalizeScope ------------------------------------------------------------

/// The `scopes` argument shape — JS accepts a single string OR an
/// array of values (each `normalize_string`-coerced: strings trimmed,
/// everything else `""` → dropped).
#[derive(Debug, Clone, Copy)]
pub enum ScopeInput<'a> {
    /// A single scope string — trimmed verbatim, inner spacing kept.
    Single(&'a str),
    /// An array of scope strings — each trimmed, empties dropped,
    /// joined with `" "`. Non-string JS array elements coerce to `""`
    /// and are dropped, so callers may pass only the string elements.
    Multiple(&'a [&'a str]),
}

/// `normalizeScope(scopes)` — see [`ScopeInput`].
pub fn normalize_scope(input: ScopeInput) -> String {
    match input {
        ScopeInput::Single(s) => s.trim().to_string(),
        ScopeInput::Multiple(items) => items
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// `normalizeScope` over a borrowed slice of `Value`s — the array
/// case with JS `normalize_string` per element (non-strings → `""`
/// dropped). Convenience for `&Value` callers.
pub fn normalize_scope_values(values: &[Value]) -> String {
    values
        .iter()
        .map(|v| normalize_string(Some(v)))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// ---- decodeJwtPayload ------------------------------------------------------------

/// `decodeJwtPayload(jwt)` — `None`/empty/non-3-part/malformed →
/// `None` (JS `null`). Lenient base64 (Buffer semantics) +
/// `from_utf8_lossy`, same as the JS original.
pub fn decode_jwt_payload(jwt: Option<&str>) -> Option<Value> {
    decode_jwt_payload_str(jwt?)
}

// ---- normalizeKiroExternalIdpAuth -----------------------------------------------

/// `providerSpecificData` — the fixed-shape member of the normalized
/// auth (`profileArn`, `region`, `authMethod`, `provider`, `clientId`,
/// `tokenEndpoint`, `scope`).
#[derive(Debug, Clone, PartialEq)]
pub struct KiroProviderSpecificData {
    /// `profile_arn`/`profileArn` (required).
    pub profile_arn: String,
    /// `region`, defaulting to `"us-east-1"`.
    pub region: String,
    /// `client_id`/`clientId` (required).
    pub client_id: String,
    /// Validated Microsoft `token_endpoint`.
    pub token_endpoint: String,
    /// Normalized scope string (required, non-empty).
    pub scope: String,
}

impl KiroProviderSpecificData {
    /// The JS object — keys in `profileArn`, `region`, `authMethod`,
    /// `provider`, `clientId`, `tokenEndpoint`, `scope` order.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("profileArn".into(), Value::String(self.profile_arn.clone()));
        m.insert("region".into(), Value::String(self.region.clone()));
        m.insert(
            "authMethod".into(),
            Value::String(AUTH_METHOD_EXTERNAL_IDP.into()),
        );
        m.insert(
            "provider".into(),
            Value::String(PROVIDER_CLI_PROXY_API.into()),
        );
        m.insert("clientId".into(), Value::String(self.client_id.clone()));
        m.insert(
            "tokenEndpoint".into(),
            Value::String(self.token_endpoint.clone()),
        );
        m.insert("scope".into(), Value::String(self.scope.clone()));
        Value::Object(m)
    }
}

/// The normalized CLIProxyAPI Kiro `external_idp` credentials —
/// `accessToken`, `refreshToken`, `expiresAt` (ISO-8601), `email`
/// (verbatim first-truthy JSON or `None` for JS `null`), and
/// `providerSpecificData`.
#[derive(Debug, Clone, PartialEq)]
pub struct KiroExternalIdpAuth {
    /// `access_token`/`accessToken` (required).
    pub access_token: String,
    /// `refresh_token`/`refreshToken` (required).
    pub refresh_token: String,
    /// `expiresAt` — ISO-8601 `toISOString` form.
    pub expires_at: String,
    /// First truthy of `input.email` → JWT `email` /
    /// `preferred_username` / `upn` / `sub`; `None` for JS `null`.
    /// Echoed verbatim — may be any JSON type.
    pub email: Option<Value>,
    /// The `providerSpecificData` member.
    pub provider_specific_data: KiroProviderSpecificData,
}

impl KiroExternalIdpAuth {
    /// The JS result object — keys in `accessToken`, `refreshToken`,
    /// `expiresAt`, `email`, `providerSpecificData` order.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("accessToken".into(), Value::String(self.access_token.clone()));
        m.insert(
            "refreshToken".into(),
            Value::String(self.refresh_token.clone()),
        );
        m.insert("expiresAt".into(), Value::String(self.expires_at.clone()));
        m.insert(
            "email".into(),
            self.email.clone().unwrap_or(Value::Null),
        );
        m.insert(
            "providerSpecificData".into(),
            self.provider_specific_data.to_value(),
        );
        Value::Object(m)
    }
}

/// `normalizeScope` over the `scopes`/`scope` member of an auth
/// object: array → [`normalize_scope_values`], otherwise the
/// `normalize_string` of the single value.
fn normalize_scope_member(v: Option<&Value>) -> String {
    match v {
        Some(Value::Array(a)) => normalize_scope_values(a),
        other => normalize_string(other),
    }
}

/// `normalizeKiroExternalIdpAuth(rawAuth)` — `rawAuth` is the
/// CLIProxyAPI auth JSON: a JSON **string** (parsed first — invalid
/// JSON → `"CLIProxyAPI auth JSON is invalid"`) or an object/array.
/// Non-object/empty input → `"CLIProxyAPI auth JSON is required"`.
///
/// Required members (each `x || xCamel` alias pair, `normalize_string`
/// trimmed): `access_token`, `refresh_token`, `client_id`,
/// `profile_arn`, non-empty `scope`, and a valid Microsoft
/// `token_endpoint`. `auth_method`/`authMethod`, when present and
/// non-empty, must be `"external_idp"`.
pub fn normalize_kiro_external_idp_auth(raw_auth: &Value) -> Result<KiroExternalIdpAuth, String> {
    // `let input = rawAuth; if (typeof input === "string") JSON.parse`
    let mut input = raw_auth.clone();
    if let Value::String(s) = raw_auth {
        match serde_json::from_str::<Value>(s) {
            Ok(v) => input = v,
            Err(_) => return Err("CLIProxyAPI auth JSON is invalid".to_string()),
        }
    }
    // `if (!input || typeof input !== "object")` — arrays pass.
    let obj_ok = match &input {
        Value::Object(_) | Value::Array(_) => truthy(Some(&input)),
        _ => false,
    };
    if !obj_ok {
        return Err("CLIProxyAPI auth JSON is required".to_string());
    }
    let input_obj = &input;

    let auth_method = normalize_string(first_truthy(input_obj, &["auth_method", "authMethod"]));
    if !auth_method.is_empty() && auth_method != AUTH_METHOD_EXTERNAL_IDP {
        return Err(
            "Only external_idp Kiro auth is supported by this importer".to_string(),
        );
    }

    let access_token =
        normalize_string(first_truthy(input_obj, &["access_token", "accessToken"]));
    let refresh_token =
        normalize_string(first_truthy(input_obj, &["refresh_token", "refreshToken"]));
    let client_id = normalize_string(first_truthy(input_obj, &["client_id", "clientId"]));
    let token_endpoint = validate_microsoft_token_endpoint(
        first_truthy(input_obj, &["token_endpoint", "tokenEndpoint"])
            .and_then(Value::as_str),
    )?;
    let profile_arn =
        normalize_string(first_truthy(input_obj, &["profile_arn", "profileArn"]));
    let region = {
        let r = normalize_string(prop(input_obj, "region"));
        if r.is_empty() {
            DEFAULT_REGION.to_string()
        } else {
            r
        }
    };
    let scope = normalize_scope_member(first_truthy(input_obj, &["scopes", "scope"]));

    if access_token.is_empty() {
        return Err("access_token is required".to_string());
    }
    if refresh_token.is_empty() {
        return Err("refresh_token is required".to_string());
    }
    if client_id.is_empty() {
        return Err("client_id is required".to_string());
    }
    if scope.is_empty() {
        return Err("scopes is required".to_string());
    }
    if profile_arn.is_empty() {
        return Err("profile_arn is required".to_string());
    }

    // `input.email || payload?.email || … || null`
    let payload = decode_jwt_payload_str(&access_token);
    let mut email = prop(input_obj, "email").cloned();
    if email.as_ref().is_none_or(|v| !truthy(Some(v))) {
        email = None;
        if let Some(p) = &payload {
            for k in ["email", "preferred_username", "upn", "sub"] {
                if let Some(v) = prop(p, k)
                    && truthy(Some(v))
                {
                    email = Some(v.clone());
                    break;
                }
            }
        }
    }

    Ok(KiroExternalIdpAuth {
        access_token,
        refresh_token,
        expires_at: resolve_expires_at(input_obj)?,
        email,
        provider_specific_data: KiroProviderSpecificData {
            profile_arn,
            region,
            client_id,
            token_endpoint,
            scope,
        },
    })
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
