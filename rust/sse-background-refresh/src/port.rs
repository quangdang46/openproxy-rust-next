//! The Rust port of `src/sse/services/backgroundTokenRefresh.js`.
//!
//! `selectConnectionsNeedingRefresh` is the only portable export. The rest of
//! the module is js_only (see `rust-anything.json`):
//! - `runBackgroundTokenRefreshTick` — async, loads connections from SQLite
//!   and calls `checkAndRefreshToken` (network) per connection.
//! - `startBackgroundTokenRefresh` / `stopBackgroundTokenRefresh` — read
//!   `process.env`, mutate module-level `started`/timer handles and arm
//!   `setTimeout`/`setInterval`; none of that crosses the bridge.
//!
//! Fidelity notes:
//! - `getCredentialExpiryMs` and `getRefreshLeadMs` are NOT re-implemented:
//!   the JS module delegates them to the already-ported Rust crates
//!   `rust/oauth-credential-manager` and `rust/token-refresh`, so this port
//!   calls those crates' `port` functions directly (same wire `Value`
//!   representation, same `$undefined`/`$num`/`$aliasproto` markers).
//! - `nowMs = Date.now()` default: `None`/`{"$undefined":true}` reads the
//!   real clock (`SystemTime`), matching production; recorded cases pass an
//!   explicit `nowMs`.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `BACKGROUND_REFRESH_LEAD_MS` (`backgroundTokenRefresh.js:9`).
const BACKGROUND_REFRESH_LEAD_MS: f64 = 30.0 * 60.0 * 1000.0;

// ---- JS-semantics helpers (same conventions as sibling port crates) ----------

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$undefined").is_some() {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

/// JS truthiness for the JSON-representable subset.
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// `obj.key` read that never throws: nullish/primitive receiver → miss.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `String(v)` / `${v}` for the JSON-representable subset (UTF-16 units),
/// same conventions as `rust/oauth-credential-manager`'s port.
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(units) = js_bridge::js::string_units(v) {
                Some(units)
            } else if marker(v, "$date").is_some() {
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else {
                match v {
                    Value::Array(items) => {
                        // Array#toString = join(",") — null/undefined → "".
                        let mut out = String::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            if !x.is_null() && !is_undef(x) {
                                out.push_str(&String::from_utf16_lossy(
                                    &js_to_string_units(x).unwrap_or_default(),
                                ));
                            }
                        }
                        Some(out.encode_utf16().collect())
                    }
                    Value::Object(_) => Some("[object Object]".encode_utf16().collect()),
                    _ => None,
                }
            }
        }
        "number" => Some(
            js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN))
                .encode_utf16()
                .collect(),
        ),
        "boolean" => Some(
            if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            }
            .encode_utf16()
            .collect(),
        ),
        "string" => Some(js_bridge::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s.encode_utf16().collect()),
        _ => None,
    }
}

fn js_to_string(v: &Value) -> String {
    js_to_string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

/// `String.prototype.trim` whitespace set (JS WhiteSpace + LineTerminator).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '\u{0009}'..='\u{000d}'
                    | '\u{0020}'
                    | '\u{00a0}'
                    | '\u{1680}'
                    | '\u{2000}'..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
            )
    })
}

/// `Number(str)` / `+str` for the JSON string subset: trim → "" is 0,
/// decimal/float/exponent and `Infinity`; hex `0x…` accepted by JS.
fn js_string_to_number(s: &str) -> f64 {
    let t = js_trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let (neg, body, signed) = match t.strip_prefix('-') {
        Some(r) => (true, r, true),
        None => (
            false,
            t.strip_prefix('+').map_or(t, |r| r),
            t.starts_with('+'),
        ),
    };
    // HexIntegerLiteral has no sign in JS: `Number("-0x10")` is NaN.
    if !signed && let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        // HexIntegerLiteral — JS accepts `0x` + hex digits only.
        if hex.is_empty() || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return f64::NAN;
        }
        return u64::from_str_radix(hex, 16)
            .map(|n| if neg { -(n as f64) } else { n as f64 })
            .unwrap_or(f64::NAN);
    }
    // JS `Number(str)` accepts only StrNumericLiteral characters; Rust's
    // `f64::from_str` also takes `inf`/`infinity`/`NaN`, which JS rejects.
    if !body
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
    {
        return f64::NAN;
    }
    match body.parse::<f64>() {
        Ok(n) => {
            if n.is_nan() {
                f64::NAN
            } else if neg {
                -n
            } else {
                n
            }
        }
        Err(_) => f64::NAN,
    }
}

/// `ToNumber(v)` for the JSON-representable subset, used by the
/// `expiresAtMs - nowMs` subtraction. BigInt throws the V8 TypeError.
fn js_to_number(v: &Value) -> Result<f64, String> {
    match js_typeof(v) {
        "undefined" => Ok(f64::NAN),
        "object" => {
            if v.is_null() {
                Ok(0.0)
            } else if let Some(n) = js_bridge::js::as_number(v) {
                Ok(n)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                Ok(js_string_to_number(&String::from_utf16_lossy(&units)))
            } else if let Value::Array(items) = v {
                // Number(array) → ToPrimitive → join(",") → ToNumber.
                if items.is_empty() {
                    Ok(0.0)
                } else if items.len() == 1 {
                    js_to_number(&items[0])
                } else {
                    Ok(f64::NAN)
                }
            } else {
                Ok(f64::NAN)
            }
        }
        "number" => Ok(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            1.0
        } else {
            0.0
        }),
        "string" => Ok(js_string_to_number(&String::from_utf16_lossy(
            &js_bridge::js::string_units(v).unwrap_or_default(),
        ))),
        "bigint" => Err(
            "TypeError: Cannot mix BigInt and other types, use explicit conversions".to_string(),
        ),
        _ => Ok(f64::NAN),
    }
}

/// Decode a JS number result (`Value::Number`, `{"$num": …}`) to f64.
fn value_as_f64(v: &Value) -> Option<f64> {
    js_bridge::js::as_number(v)
}

/// `Date.now()` — real clock in production.
fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
        .floor()
}

// ---- exports ---------------------------------------------------------------------

/// Port of `selectConnectionsNeedingRefresh`
/// (`src/sse/services/backgroundTokenRefresh.js:48`).
///
/// The JS signature is `(connections, nowMs = Date.now())`; the generated
/// binding passes `now_ms: Option<Value>` where `None`/`{"$undefined":true}`
/// is the defaulted `Date.now()`.
pub fn select_connections_needing_refresh(
    connections: Value,
    now_ms_arg: Option<Value>,
) -> Result<Value, String> {
    // `if (!Array.isArray(connections) || connections.length === 0) return [];`
    let items = match &connections {
        Value::Array(a) if !a.is_empty() => a,
        _ => return Ok(Value::Array(Vec::new())),
    };

    let mut out = Vec::new();
    for conn in items {
        // `if (!conn) continue;`
        if !js_truthy(conn) {
            continue;
        }

        // `String(conn.authType || "").toLowerCase().replace(/_/g, "")`
        let auth_raw = safe_prop(conn, "authType")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        let auth_type = if js_truthy(&auth_raw) {
            js_to_string(&auth_raw)
        } else {
            String::new()
        };
        let normalized = auth_type
            .to_lowercase()
            .chars()
            .filter(|c| *c != '_')
            .collect::<String>();
        if normalized != "oauth" {
            continue;
        }

        // `if (!conn.refreshToken) continue;`
        let refresh_token = safe_prop(conn, "refreshToken")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        if !js_truthy(&refresh_token) {
            continue;
        }

        // `getCredentialExpiryMs(conn)` — ported in rust/oauth-credential-manager.
        let expires = oauth_credential_manager::port::get_credential_expiry_ms(conn.clone())?;
        // `expiresAtMs === null` → skip. Any non-number JS value would make the
        // subtraction NaN and fail the `<` test below, so non-numbers skip too.
        let expires_at_ms = match value_as_f64(&expires) {
            Some(n) => n,
            None if expires.is_null() => continue,
            None => continue, // NaN/unrepresentable → comparison is false in JS
        };

        // `getRefreshLeadMs(conn.provider)` — ported in rust/token-refresh.
        // May return an inherited `Object.prototype` member (function etc.):
        // `Number.isFinite(providerLead)` is then false → treated as 0.
        let provider = safe_prop(conn, "provider")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        let provider_lead = tokenrefresh_rs::port::get_refresh_lead_ms(provider)?;
        let provider_lead = value_as_f64(&provider_lead).unwrap_or(0.0);
        let provider_lead = if provider_lead.is_finite() {
            provider_lead
        } else {
            0.0
        };

        let lead_ms = provider_lead.max(BACKGROUND_REFRESH_LEAD_MS);

        // `expiresAtMs - nowMs < leadMs` — `nowMs` is ToNumber'd lazily here,
        // exactly where JS performs the subtraction: a BigInt `nowMs` throws
        // only once a connection reaches this line, and `NaN` comparisons are
        // false, matching JS.
        let now = match &now_ms_arg {
            Some(v) if !is_undef(v) => js_to_number(v)?,
            _ => now_ms(),
        };
        if expires_at_ms - now < lead_ms {
            out.push(conn.clone());
        }
    }

    Ok(Value::Array(out))
}

/// Port of `startBackgroundTokenRefresh` (`src/sse/services/backgroundTokenRefresh.js:146`).
/// js_only: env reads + `setTimeout`/`setInterval` + module timer state.
pub fn start_background_token_refresh(arg0: Option<serde_json::Value>) -> Result<bool, String> {
    let _ = &arg0;
    unimplemented!(
        "port `startBackgroundTokenRefresh` from src/sse/services/backgroundTokenRefresh.js"
    )
}

/// Port of `stopBackgroundTokenRefresh` (`src/sse/services/backgroundTokenRefresh.js:172`).
/// js_only: clears module timer handles.
pub fn stop_background_token_refresh() -> Result<serde_json::Value, String> {
    unimplemented!(
        "port `stopBackgroundTokenRefresh` from src/sse/services/backgroundTokenRefresh.js"
    )
}
