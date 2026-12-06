//! The Rust port of `open-sse/utils/geminiCookies.js`.
//!
//! `normalizeGeminiCookieInput(raw, cookieName = "__Secure-1PSID")` and
//! `normalizeGeminiValidationCookie(raw)` — pure string/JSON transforms.

#![forbid(unsafe_code)]

use serde_json::Value;

const DEFAULT_COOKIE_NAME: &str = "__Secure-1PSID";

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// JS `String.prototype.trim` — WhiteSpace + LineTerminator. Unlike Rust's
/// `char::is_whitespace`, JS trims U+FEFF and does NOT trim U+0085.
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

/// `raw.trim()` with the source's error behavior for non-strings.
fn raw_trim(raw: &Value) -> Result<String, String> {
    let units = match raw {
        Value::String(s) => s.encode_utf16().collect::<Vec<u16>>(),
        Value::Object(_) => match js_bridge::js::string_units(raw) {
            Some(u) => u,
            None => {
                return Err("TypeError: raw.trim is not a function".to_string());
            }
        },
        _ => {
            return Err(if matches!(raw, Value::Null) || is_undef(raw) {
                let k = if matches!(raw, Value::Null) {
                    "null"
                } else {
                    "undefined"
                };
                format!("TypeError: Cannot read properties of {k} (reading 'trim')")
            } else {
                "TypeError: raw.trim is not a function".to_string()
            });
        }
    };
    Ok(js_trim(&String::from_utf16_lossy(&units)).to_string())
}

/// Canonical array-index key: "0".."4294967294", no leading zeros.
fn is_array_index(k: &str) -> bool {
    if k.is_empty() || k.len() > 10 {
        return false;
    }
    if k.len() > 1 && k.starts_with('0') {
        return false;
    }
    if !k.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    k.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
}

/// `Object.entries(v)` ordering: canonical index keys ascending, then the
/// rest in insertion order. Values keep their wire form.
fn object_entries(v: &Value) -> Vec<(String, Value)> {
    match v {
        // string → per-UTF-16-unit indexed entries
        Value::String(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), js_bridge::js::utf16_string(&[u])))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        Value::Object(o) if !is_undef(v) => {
            if let Some(units) = js_bridge::js::string_units(v) {
                return units
                    .iter()
                    .enumerate()
                    .map(|(i, &u)| (i.to_string(), js_bridge::js::utf16_string(&[u])))
                    .collect();
            }
            if o.len() == 1
                && (o.contains_key("$bytes")
                    || o.contains_key("$map")
                    || o.contains_key("$set")
                    || o.contains_key("$date")
                    || o.contains_key("$num")
                    || o.contains_key("$undefined"))
            {
                // TypedArray has indexed entries; Map/Set/Date/number/undefined
                // primitives have none enumerable own.
                if let Some(bytes) = o.get("$bytes").and_then(|b| b.as_array()) {
                    return bytes
                        .iter()
                        .enumerate()
                        .filter_map(|(i, n)| n.as_u64().map(|b| (i.to_string(), Value::from(b))))
                        .collect();
                }
                return Vec::new();
            }
            let mut indexed: Vec<(u64, String, Value)> = Vec::new();
            let mut rest: Vec<(String, Value)> = Vec::new();
            for (k, val) in o {
                if is_array_index(k) {
                    indexed.push((k.parse::<u64>().unwrap_or(0), k.clone(), val.clone()));
                } else {
                    rest.push((k.clone(), val.clone()));
                }
            }
            indexed.sort_by_key(|(n, _, _)| *n);
            indexed
                .into_iter()
                .map(|(_, k, v)| (k, v))
                .chain(rest)
                .collect()
        }
        _ => Vec::new(),
    }
}

/// `cookiePairsFromJson` — returns `""`-joined pairs or `None` when the input
/// doesn't start with `{` (caller then falls to the `=` check).
fn cookie_pairs_from_json(raw: &str) -> Option<String> {
    if !raw.starts_with('{') {
        return None;
    }
    let parsed: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return Some(String::new()),
    };
    // parsed is always a plain object here (input starts with '{');
    // null.cookies would throw → catch → [].
    let Value::Object(root) = &parsed else {
        return Some(String::new());
    };
    if matches!(parsed, Value::Null) {
        return Some(String::new());
    }
    // parsed.cookies && typeof === "object" && !Array.isArray → use it, else parsed.
    let cookies = match root.get("cookies") {
        Some(c) if truthy(c) && matches!(c, Value::Object(_)) => c.clone(),
        _ => parsed.clone(),
    };
    let mut pairs = Vec::new();
    for (name, value) in object_entries(&cookies) {
        // typeof value === "string" && value.trim().length > 0
        let s = match &value {
            Value::String(s) => s.clone(),
            Value::Object(_) => match js_bridge::js::string_units(&value) {
                Some(u) => String::from_utf16_lossy(&u),
                None => continue,
            },
            _ => continue,
        };
        if js_trim(&s).is_empty() {
            continue;
        }
        pairs.push(format!("{}={}", name, js_trim(&s)));
    }
    Some(pairs.join("; "))
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !is_undef(v),
    }
}

/// Port of `normalizeGeminiCookieInput` (`geminiCookies.js:18`).
pub fn normalize_gemini_cookie_input(
    raw: Value,
    cookie_name: Option<String>,
) -> Result<Value, String> {
    let trimmed = raw_trim(&raw)?;
    if trimmed.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if let Some(joined) = cookie_pairs_from_json(&trimmed)
        && !joined.is_empty()
    {
        return Ok(Value::String(joined));
    }
    if trimmed.contains('=') {
        return Ok(Value::String(trimmed));
    }
    // `${cookieName}=${trimmed}` — cookieName default "__Secure-1PSID";
    // the bridge only delivers strings/undefined for this param.
    let name = cookie_name.unwrap_or_else(|| DEFAULT_COOKIE_NAME.to_string());
    Ok(Value::String(format!("{}={}", name, trimmed)))
}

/// `String.prototype.replace(/^cookie:\s*/i, "")` — case-insensitive,
/// `\s` is the JS whitespace set (incl. U+FEFF).
fn strip_cookie_prefix(s: &str) -> String {
    let lower_prefix = "cookie:";
    // /^cookie:\s*/i — ASCII case-insensitive prefix, then JS \s* whitespace.
    if s.get(..lower_prefix.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(lower_prefix))
    {
        return s[lower_prefix.len()..]
            .trim_start_matches(is_js_trim)
            .to_string();
    }
    s.to_string()
}

/// Port of `normalizeGeminiValidationCookie` (`geminiCookies.js:32`).
pub fn normalize_gemini_validation_cookie(raw: Value) -> Result<Value, String> {
    let trimmed = raw_trim(&raw)?;
    let stripped = strip_cookie_prefix(&trimmed);
    // normalizeGeminiCookieInput(stripped) with default cookie name.
    let cookie = if stripped.is_empty() {
        String::new()
    } else if let Some(joined) = cookie_pairs_from_json(&stripped) {
        if joined.is_empty() {
            if stripped.contains('=') {
                stripped.clone()
            } else {
                format!("{}={}", DEFAULT_COOKIE_NAME, stripped)
            }
        } else {
            joined
        }
    } else if stripped.contains('=') {
        stripped.clone()
    } else {
        format!("{}={}", DEFAULT_COOKIE_NAME, stripped)
    };
    if cookie.is_empty() {
        return Ok(Value::Null);
    }
    // find part starting (case-insensitively) with "__secure-1psid="
    let psid = cookie
        .split(';')
        .map(js_trim)
        .find(|p| p.to_lowercase().starts_with("__secure-1psid="))
        .map(|p| p.to_string());
    let Some(psid) = psid else {
        return Ok(Value::Null);
    };
    let eq = psid.find('=').unwrap_or(0);
    if js_trim(&psid[eq + 1..]).is_empty() {
        return Ok(Value::Null);
    }
    Ok(Value::String(cookie))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_psid() {
        let out = normalize_gemini_cookie_input(Value::String("abc123".into()), None).unwrap();
        assert_eq!(out, Value::String("__Secure-1PSID=abc123".into()));
    }

    #[test]
    fn json_cookies() {
        let raw = r#"{"cookies":{"__Secure-1PSID":"  v  ","other":5,"empty":"  "}}"#;
        let out = normalize_gemini_cookie_input(Value::String(raw.into()), None).unwrap();
        assert_eq!(out, Value::String("__Secure-1PSID=v".into()));
    }

    #[test]
    fn validation_requires_psid() {
        assert_eq!(
            normalize_gemini_validation_cookie(Value::String("a=b".into())).unwrap(),
            Value::Null
        );
        assert_eq!(
            normalize_gemini_validation_cookie(Value::String("__Secure-1PSID=x; a=b".into()))
                .unwrap(),
            Value::String("__Secure-1PSID=x; a=b".into())
        );
    }
}
