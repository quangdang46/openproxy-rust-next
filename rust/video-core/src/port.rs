//! The Rust port of `open-sse/handlers/videoCore.js`.
//!
//! `getVideoConfig` and `sanitizeSecrets` are portable. `handleVideoProxyCore`
//! is js_only (fetch, AbortSignal, token refresh, Response objects — IO).
//! `VIDEO_ACTIONS` is a const Set, not a function export — unchanged JS-side.
//!
//! `getVideoConfig` reads `PROVIDER_MEDIA[provider]?.videoConfig` — snapshot
//! of the 7 registry entries that declare `videoConfig` (verified against
//! `open-sse/providers/index.js` at port time).

#![forbid(unsafe_code)]

use serde_json::Value;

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

fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `obj.key` read that never throws: nullish/primitive → miss.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

fn from_units(u: Vec<u16>) -> Value {
    js_bridge::js::utf16_string(&u)
}

/// `String(v)`/`${v}` for the JSON-representable subset (UTF-16 units).
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(u) = js_bridge::js::string_units(v) {
                Some(u)
            } else if marker(v, "$date").is_some() {
                // Date#toString is locale/TZ dependent; producers only feed
                // ISO strings through sanitizeSecrets anyway.
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$map").is_some() {
                Some("[object Map]".encode_utf16().collect())
            } else if marker(v, "$set").is_some() {
                Some("[object Set]".encode_utf16().collect())
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                Some(
                    bytes
                        .iter()
                        .map(|b| {
                            js_bridge::js::as_number(b)
                                .map(|n| {
                                    if !n.is_finite() {
                                        0u8
                                    } else {
                                        n.trunc().rem_euclid(256.0) as u8
                                    }
                                })
                                .unwrap_or(0)
                                .to_string()
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                        .encode_utf16()
                        .collect(),
                )
            } else {
                match v {
                    Value::Array(items) => {
                        // Array#toString = join(",") — null/undefined → "".
                        let mut out = String::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            if !is_nullish(x) {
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

/// `ToPropertyKey(provider)` for the `PROVIDER_MEDIA[provider]` lookup.
fn to_property_key(v: &Value) -> Vec<u16> {
    js_to_string_units(v).unwrap_or_default()
}

// ---- getVideoConfig ---------------------------------------------------------------

fn video_config_table() -> Vec<(&'static str, Value)> {
    vec![
        ("grok-web", serde_json::json!({ "executorDriven": true })),
        (
            "openrouter",
            serde_json::json!({
                "baseUrl": "https://openrouter.ai/api/v1/videos",
                "headers": {
                    "HTTP-Referer": "https://endpoint-proxy.local",
                    "X-Title": "Endpoint Proxy"
                }
            }),
        ),
        (
            "vertex",
            serde_json::json!({ "baseUrl": "https://aiplatform.googleapis.com" }),
        ),
        (
            "xai",
            serde_json::json!({ "baseUrl": "https://api.x.ai/v1/videos" }),
        ),
        ("muse-web", serde_json::json!({ "executorDriven": true })),
        (
            "veoaifree-web",
            serde_json::json!({ "executorDriven": true }),
        ),
        ("uc-web", serde_json::json!({ "executorDriven": true })),
    ]
}

/// Port of `getVideoConfig` (`videoCore.js:17`).
pub fn get_video_config(provider: serde_json::Value) -> Result<serde_json::Value, String> {
    let key = to_property_key(&provider);
    for (id, cfg) in video_config_table() {
        if key == id.encode_utf16().collect::<Vec<u16>>() {
            // `|| null` — every snapshot entry is a truthy object.
            return Ok(cfg);
        }
    }
    Ok(Value::Null)
}

// ---- sanitizeSecrets ---------------------------------------------------------------

const JS_WS: &[u16] = &[
    0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004,
    0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
];

fn is_js_ws(u: u16) -> bool {
    JS_WS.contains(&u)
}

fn ascii_lower(u: u16) -> u16 {
    if (b'A' as u16..=b'Z' as u16).contains(&u) {
        u + 32
    } else {
        u
    }
}

/// `/Bearer\s+[A-Za-z0-9._~+/=-]{8,}/gi` on UTF-16 units → "Bearer [redacted]".
fn redact_bearer(u: &[u16]) -> Vec<u16> {
    const BEARER: &[u16] = &[
        b'b' as u16,
        b'e' as u16,
        b'a' as u16,
        b'r' as u16,
        b'e' as u16,
        b'r' as u16,
    ];
    let is_token = |c: u16| {
        (c <= 0x7f && (c as u8).is_ascii_alphanumeric())
            || [
                b'.' as u16,
                b'_' as u16,
                b'~' as u16,
                b'+' as u16,
                b'/' as u16,
                b'=' as u16,
                b'-' as u16,
            ]
            .contains(&c)
    };
    let mut out = Vec::with_capacity(u.len());
    let mut i = 0usize;
    while i < u.len() {
        // case-insensitive "bearer" at i
        let matched = u.len() - i >= BEARER.len()
            && BEARER
                .iter()
                .enumerate()
                .all(|(k, b)| ascii_lower(u[i + k]) == *b);
        if !matched {
            out.push(u[i]);
            i += 1;
            continue;
        }
        // \s+ then ≥8 token chars
        let mut j = i + BEARER.len();
        let ws_start = j;
        while j < u.len() && is_js_ws(u[j]) {
            j += 1;
        }
        if j == ws_start {
            out.push(u[i]);
            i += 1;
            continue;
        }
        let tok_start = j;
        while j < u.len() && is_token(u[j]) {
            j += 1;
        }
        if j - tok_start >= 8 {
            out.extend("Bearer [redacted]".encode_utf16());
            i = j;
        } else {
            out.push(u[i]);
            i += 1;
        }
    }
    out
}

/// `out.split(secret).join("[redacted]")` — literal UTF-16 replace-all.
fn replace_all_units(hay: &[u16], needle: &[u16], repl: &[u16]) -> Vec<u16> {
    if needle.is_empty() {
        return hay.to_vec();
    }
    let mut out = Vec::with_capacity(hay.len());
    let mut i = 0usize;
    while i < hay.len() {
        if i + needle.len() <= hay.len() && &hay[i..i + needle.len()] == needle {
            out.extend_from_slice(repl);
            i += needle.len();
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    out
}

/// Port of `sanitizeSecrets` (`videoCore.js:96`).
pub fn sanitize_secrets(
    text: serde_json::Value,
    credentials: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    // `if (!text) return text;` — falsy values pass through unchanged.
    if !js_truthy(&text) {
        return Ok(text);
    }
    let mut out = redact_bearer(&js_to_string_units(&text).unwrap_or_default());

    let creds = credentials.unwrap_or(Value::Null);
    let repl: Vec<u16> = "[redacted]".encode_utf16().collect();
    for key in ["accessToken", "refreshToken", "apiKey"] {
        if let Some(secret) = safe_prop(&creds, key)
            && js_typeof(secret) == "string"
            && let Some(su) = js_bridge::js::string_units(secret)
            && su.len() >= 8
        {
            out = replace_all_units(&out, &su, &repl);
        }
    }
    Ok(from_units(out))
}
