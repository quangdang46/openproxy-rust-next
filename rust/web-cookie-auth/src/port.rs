//! The Rust port of `open-sse/utils/webCookieAuth.js`.
//!
//! Cookie-input normalization for web-cookie providers: bare value,
//! `name=value`, full DevTools blob, or cookie-editor JSON → `Cookie` header.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `String.prototype.trim` — trims U+FEFF, does NOT trim U+0085.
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
    ) || (c.is_whitespace() && !matches!(c, '\u{0085}'))
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_trim)
}

/// JS truthiness.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Object(_) => !is_undef(v),
        Value::Array(_) => true,
    }
}

/// JS `String(value)` / template `${value}` coercion.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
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
        Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(f)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if let Some(b) = marker(v, "$bytes").and_then(|b| b.as_array()) {
                b.iter()
                    .filter_map(|n| n.as_u64())
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            } else if marker(v, "$map").is_some() {
                "[object Map]".to_string()
            } else if marker(v, "$set").is_some() {
                "[object Set]".to_string()
            } else if marker(v, "$undefined").is_some() {
                "undefined".to_string()
            } else if marker(v, "$date").is_some() {
                // String(new Date(...)) is locale/tz dependent; unreachable via
                // JSON args (Date serializes to an ISO string first).
                "[object Date]".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// `String(rawValue ?? "")`.
fn string_coalesce(v: &Value) -> String {
    if matches!(v, Value::Null) || is_undef(v) {
        String::new()
    } else {
        js_to_string(v)
    }
}

/// `(rawValue || "").trim()` — falsy → "", string → JS-trimmed,
/// truthy non-string → the V8 TypeError.
fn or_trimmed(v: &Value) -> Result<String, String> {
    if !truthy(v) {
        return Ok(String::new());
    }
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Object(_) => match js_bridge::js::string_units(v) {
            Some(u) => String::from_utf16_lossy(&u),
            None => {
                return Err("TypeError: (rawValue || \"\").trim is not a function".into());
            }
        },
        _ => return Err("TypeError: (rawValue || \"\").trim is not a function".into()),
    };
    Ok(js_trim(&s).to_string())
}

/// `str.replace(/^bearer\s+/i, "")` — "bearer" + at least one JS whitespace.
fn strip_bearer(s: &str) -> &str {
    if s.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("bearer")) {
        let rest = &s[6..];
        let t = rest.trim_start_matches(is_js_trim);
        if t.len() < rest.len() {
            return t;
        }
    }
    s
}

/// `str.replace(/^cookie:/i, "")` — bare "cookie:" prefix, no whitespace req.
fn strip_cookie_colon(s: &str) -> &str {
    if s.get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("cookie:"))
    {
        &s[7..]
    } else {
        s
    }
}

/// Body of `stripCookieInputPrefix` once `rawValue` is a string.
fn strip_prefix_str(trimmed: &str) -> String {
    let s = strip_bearer(trimmed);
    js_trim(strip_cookie_colon(s)).to_string()
}

/// Port of `stripCookieInputPrefix` (`webCookieAuth.js:5`).
pub fn strip_cookie_input_prefix(raw_value: Value) -> Result<Value, String> {
    let trimmed = or_trimmed(&raw_value)?;
    if trimmed.is_empty() {
        return Ok(Value::String(String::new()));
    }
    Ok(Value::String(strip_prefix_str(&trimmed)))
}

/// `parseJsonCookiesToHeader` on an already-normalized string.
/// Returns `Ok(None)` for the JS `null` result.
fn parse_json_cookies_str(trimmed: &str) -> Result<Option<String>, String> {
    if trimmed.is_empty() || !(trimmed.starts_with('[') || trimmed.starts_with('{')) {
        return Ok(None);
    }
    let parsed: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    // `if (!Array.isArray(parsed)) parsed = parsed?.cookies`
    let arr = if parsed.is_array() {
        parsed
    } else {
        match &parsed {
            Value::Object(o) => o.get("cookies").cloned().unwrap_or(Value::Null),
            _ => Value::Null,
        }
    };
    let Value::Array(items) = arr else {
        return Ok(None);
    };
    if items.is_empty() {
        return Ok(Some(String::new()));
    }
    let mut parts = Vec::with_capacity(items.len());
    for (i, entry) in items.iter().enumerate() {
        let Value::Object(e) = entry else {
            return Err(format!(
                "Invalid cookie JSON at index {i}: expected an object"
            ));
        };
        let name = e.get("name");
        let name_ok = matches!(name, Some(Value::String(s)) if !s.is_empty());
        if !name_ok {
            return Err(format!(
                "Invalid cookie JSON at index {i}: missing required field 'name'"
            ));
        }
        let value_ok = matches!(e.get("value"), Some(Value::String(_)));
        if !value_ok {
            return Err(format!(
                "Invalid cookie JSON at index {i}: missing required field 'value'"
            ));
        }
        // SAFETY: both checks above guarantee String values.
        let n = name.and_then(|v| v.as_str()).unwrap_or("");
        let val = e.get("value").and_then(|v| v.as_str()).unwrap_or("");
        parts.push(format!("{n}={val}"));
    }
    Ok(Some(parts.join("; ")))
}

/// Port of `parseJsonCookiesToHeader` (`webCookieAuth.js:25`).
pub fn parse_json_cookies_to_header(raw_value: Value) -> Result<Value, String> {
    let trimmed = or_trimmed(&raw_value)?;
    match parse_json_cookies_str(&trimmed)? {
        Some(s) => Ok(Value::String(s)),
        None => Ok(Value::Null),
    }
}

/// Port of `normalizeCookieHeaderInput` (`webCookieAuth.js:59`).
pub fn normalize_cookie_header_input(raw_value: Value) -> Result<Value, String> {
    let stripped = strip_prefix_str(&or_trimmed_from_string_coalesce(&raw_value)?);
    if let Some(s) = parse_json_cookies_str(&stripped)? {
        return Ok(Value::String(s));
    }
    if stripped.starts_with('[') || stripped.starts_with('{') {
        return Err(
            "Invalid cookie JSON: expected an array of cookie objects or an object with a cookies array"
                .into(),
        );
    }
    Ok(Value::String(stripped))
}

/// `String(rawValue ?? "")` then `.trim()` — for `normalizeCookieHeaderInput`,
/// which stringifies before stripping (never throws on non-strings).
fn or_trimmed_from_string_coalesce(v: &Value) -> Result<String, String> {
    Ok(js_trim(&string_coalesce(v)).to_string())
}

/// Port of `normalizeSessionCookieHeader` (`webCookieAuth.js:69`).
pub fn normalize_session_cookie_header(
    raw_value: Value,
    default_cookie_name: Value,
) -> Result<Value, String> {
    let stripped = strip_prefix_str(&or_trimmed(&raw_value)?);
    if stripped.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if let Some(s) = parse_json_cookies_str(&stripped)? {
        return Ok(Value::String(s));
    }
    if stripped.contains('=') {
        return Ok(Value::String(stripped));
    }
    Ok(Value::String(format!(
        "{}={}",
        js_to_string(&default_cookie_name),
        stripped
    )))
}

const COOKIE_ATTRIBUTE_NAMES: [&str; 7] = [
    "path", "domain", "expires", "max-age", "secure", "httponly", "samesite",
];

/// Port of `toPlaywrightCookies` (`webCookieAuth.js:103`).
pub fn to_playwright_cookies(raw_value: Value, default_domain: Value) -> Result<Value, String> {
    let s = if truthy(&raw_value) {
        js_to_string(&raw_value)
    } else {
        String::new()
    };
    let domain_str = if truthy(&default_domain) {
        js_to_string(&default_domain)
    } else {
        String::new()
    };
    let bare_domain = domain_str
        .strip_prefix('.')
        .unwrap_or(&domain_str)
        .to_string();
    let mut entries = Vec::new();
    for part in s.split(';') {
        let trimmed = js_trim(part);
        if trimmed.is_empty() {
            continue;
        }
        let Some(eq) = trimmed.find('=') else {
            continue;
        };
        if eq == 0 {
            continue;
        }
        let name = js_trim(&trimmed[..eq]);
        let value = js_trim(&trimmed[eq + 1..]);
        if name.is_empty() || value.is_empty() {
            continue;
        }
        if COOKIE_ATTRIBUTE_NAMES.contains(&name.to_lowercase().as_str()) {
            continue;
        }
        let mut o = Map::new();
        o.insert("name".into(), Value::String(name.to_string()));
        o.insert("value".into(), Value::String(value.to_string()));
        if name.starts_with("__Host-") {
            o.insert("domain".into(), Value::String(bare_domain.clone()));
        } else {
            o.insert("domain".into(), default_domain.clone());
        }
        o.insert("path".into(), Value::String("/".into()));
        o.insert("secure".into(), Value::Bool(true));
        entries.push(Value::Object(o));
    }
    Ok(Value::Array(entries))
}

/// `cookieName.replace(...)` receiver check for `extractCookieValue`.
fn cookie_name_string(cookie_name: &Value) -> Result<String, String> {
    match cookie_name {
        Value::String(s) => Ok(s.clone()),
        Value::Object(_) => match js_bridge::js::string_units(cookie_name) {
            Some(u) => Ok(String::from_utf16_lossy(&u)),
            None => Err("TypeError: cookieName.replace is not a function".into()),
        },
        Value::Null => Err("TypeError: Cannot read properties of null (reading 'replace')".into()),
        v if is_undef(v) => {
            Err("TypeError: Cannot read properties of undefined (reading 'replace')".into())
        }
        _ => Err("TypeError: cookieName.replace is not a function".into()),
    }
}

/// Position `p` is a valid `(?:^|;\s*)` prefix for a match starting at `p`:
/// `p == 0`, or walking back over JS whitespace lands on `;`.
fn valid_pair_prefix(hay: &str, p: usize) -> bool {
    if p == 0 {
        return true;
    }
    // `;\s*` immediately before the match: walk back over JS whitespace,
    // the char before the whitespace run must be ';'.
    hay[..p].trim_end_matches(is_js_trim).ends_with(';')
}

/// Find `name=` at a valid prefix position; return the byte index just past '='.
fn find_pair_eq(hay: &str, name: &str) -> Option<usize> {
    let mut start = 0;
    while start + name.len() <= hay.len() {
        let rel = hay[start..].find(name)?;
        let p = start + rel;
        let after_name = p + name.len();
        if !hay[after_name..].starts_with('=') {
            start = p + 1;
            continue;
        }
        if valid_pair_prefix(hay, p) {
            return Some(after_name + 1);
        }
        start = p + 1;
    }
    None
}

/// `(?:^|;\s*)name=([^;\s]+)` — first match's capture group, or "".
fn regex_extract_value(hay: &str, name: &str) -> String {
    let mut start = 0;
    while start + name.len() <= hay.len() {
        let Some(rel) = hay[start..].find(name) else {
            return String::new();
        };
        let p = start + rel;
        let after_name = p + name.len();
        if !hay[after_name..].starts_with('=') {
            start = p + 1;
            continue;
        }
        if valid_pair_prefix(hay, p) {
            let vstart = after_name + 1;
            let mut vend = vstart;
            for (i, c) in hay[vstart..].char_indices() {
                if c == ';' || is_js_trim(c) {
                    break;
                }
                vend = vstart + i + c.len_utf8();
            }
            if vend > vstart {
                return hay[vstart..vend].to_string();
            }
        }
        start = p + 1;
    }
    String::new()
}

/// Port of `extractCookieValue` (`webCookieAuth.js:138`).
pub fn extract_cookie_value(raw_value: Value, cookie_name: Value) -> Result<Value, String> {
    let trimmed = strip_prefix_str(&or_trimmed(&raw_value)?);
    if trimmed.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if trimmed.contains(';') {
        let name = cookie_name_string(&cookie_name)?;
        return Ok(Value::String(regex_extract_value(&trimmed, &name)));
    }
    let prefix = format!("{}=", js_to_string(&cookie_name));
    if let Some(rest) = trimmed.strip_prefix(&prefix) {
        return Ok(Value::String(rest.to_string()));
    }
    Ok(Value::String(trimmed))
}

/// Port of `buildGrokCookieHeader` (`webCookieAuth.js:164`).
pub fn build_grok_cookie_header(raw_value: Value) -> Result<Value, String> {
    let sso = extract_cookie_value(raw_value.clone(), Value::String("sso".into()))?;
    let sso_str = match &sso {
        Value::String(s) => s.clone(),
        _ => String::new(),
    };
    if sso_str.is_empty() {
        return Ok(Value::String(String::new()));
    }
    let mut parts = vec![format!("sso={sso_str}")];
    // `new RegExp("(?:^|;\\s*)" + name + "=").test(rawValue)` — ToString(rawValue).
    let test_str = js_to_string(&raw_value);
    for name in ["sso-rw", "cf_clearance", "__cf_bm"] {
        if find_pair_eq(&test_str, name).is_some() {
            let value = extract_cookie_value(raw_value.clone(), Value::String(name.to_string()))?;
            if let Value::String(v) = &value
                && !v.is_empty()
            {
                parts.push(format!("{name}={v}"));
            }
        }
    }
    Ok(Value::String(parts.join("; ")))
}

/// Port of `normalizeSessionCookieHeaders` (`webCookieAuth.js:184`).
pub fn normalize_session_cookie_headers(
    raw_values: Value,
    default_cookie_name: Value,
) -> Result<Value, String> {
    // `for (const rawValue of rawValues)` — strings iterate code points,
    // Map iterates [k,v] pairs, Set its values, TypedArray its numbers.
    let elements: Vec<Value> = match &raw_values {
        Value::Array(items) => items.clone(),
        Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        Value::Object(_) => {
            if let Some(units) = js_bridge::js::string_units(&raw_values) {
                // code points: pair high+low surrogates, lone stays lone
                let mut out = Vec::new();
                let mut i = 0;
                while i < units.len() {
                    let u = units[i];
                    if (0xD800..0xDC00).contains(&u)
                        && i + 1 < units.len()
                        && (0xDC00..0xE000).contains(&units[i + 1])
                    {
                        out.push(js_bridge::js::utf16_string(&units[i..i + 2]));
                        i += 2;
                    } else {
                        out.push(js_bridge::js::utf16_string(&units[i..i + 1]));
                        i += 1;
                    }
                }
                out
            } else if marker(&raw_values, "$set")
                .and_then(|s| s.as_array())
                .is_some()
            {
                marker(&raw_values, "$set")
                    .and_then(|s| s.as_array())
                    .cloned()
                    .unwrap_or_default()
            } else if marker(&raw_values, "$map").is_some() {
                // yields [k,v] arrays → all skipped by the typeof check
                Vec::new()
            } else if marker(&raw_values, "$bytes").is_some() {
                // yields numbers → all skipped
                Vec::new()
            } else {
                return Err("TypeError: rawValues is not iterable".into());
            }
        }
        _ => return Err("TypeError: rawValues is not iterable".into()),
    };
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for el in elements {
        // `typeof rawValue !== "string"` — $utf16 markers are strings.
        let is_string = matches!(el, Value::String(_))
            || matches!(&el, Value::Object(_) if js_bridge::js::string_units(&el).is_some());
        if !is_string {
            continue;
        }
        let normalized = normalize_session_cookie_header(el, default_cookie_name.clone())?;
        let Value::String(ns) = &normalized else {
            continue;
        };
        if ns.is_empty() || seen.iter().any(|s| s == ns) {
            continue;
        }
        seen.push(ns.clone());
        out.push(normalized);
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Value {
        Value::String(v.into())
    }

    #[test]
    fn strip_prefix() {
        assert_eq!(
            strip_cookie_input_prefix(s("  Bearer cookie: a=b  ")).unwrap(),
            s("a=b")
        );
        assert_eq!(strip_cookie_input_prefix(s("x")).unwrap(), s("x"));
        assert_eq!(strip_cookie_input_prefix(s("")).unwrap(), s(""));
    }

    #[test]
    fn json_header() {
        let raw = s(r#"[{"name":"a","value":"1"},{"name":"b","value":""}]"#);
        assert_eq!(parse_json_cookies_to_header(raw).unwrap(), s("a=1; b="));
    }

    #[test]
    fn playwright_host_cookie() {
        let out = to_playwright_cookies(s("__Host-a=1; Path=/; b=2"), s(".ex.com")).unwrap();
        let Value::Array(items) = out else { panic!() };
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["domain"], s("ex.com"));
        assert_eq!(items[1]["domain"], s(".ex.com"));
    }

    #[test]
    fn grok_header() {
        assert_eq!(
            build_grok_cookie_header(s("sso=tok; sso-rw=rw; other=x")).unwrap(),
            s("sso=tok; sso-rw=rw")
        );
        // bare non-sso value still becomes the sso cookie (JS pass-through)
        assert_eq!(build_grok_cookie_header(s("x=1")).unwrap(), s("sso=x=1"));
        assert_eq!(build_grok_cookie_header(s("")).unwrap(), s(""));
    }
}
