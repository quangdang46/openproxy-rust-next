//! The Rust port of `open-sse/utils/awsSigv4.js`.
//!
//! AWS Signature Version 4 request signing: `escapeUri` and `signAwsRequest`.

#![forbid(unsafe_code)]

use hmac::{Hmac, Mac};
use serde_json::{Map, Value};
use sha2::Sha256;

const SIGV4: (&str, &str, &str, &str, &str) = (
    "AWS4-HMAC-SHA256",
    "aws4_request",
    "AWS4",
    "x-amz-date",
    "x-amz-security-token",
);

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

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
                "[object Date]".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// UTF-16 units of a JS string value (`$utf16` markers included).
fn string_units(v: &Value) -> Option<Vec<u16>> {
    js_bridge::js::string_units(v)
}

fn lone_surrogate(units: &[u16]) -> bool {
    let mut i = 0;
    while i < units.len() {
        let u = units[i];
        if (0xD800..0xDC00).contains(&u) {
            if i + 1 >= units.len() || !(0xDC00..0xE000).contains(&units[i + 1]) {
                return true;
            }
            i += 2;
        } else if (0xDC00..0xE000).contains(&u) {
            return true;
        } else {
            i += 1;
        }
    }
    false
}

/// `escapeUri(value)` — `encodeURIComponent(value)` then escape `!'()*`.
/// Net effect: only RFC3986 unreserved `[A-Za-z0-9-._~]` survives.
pub fn escape_uri(value: Value) -> Result<Value, String> {
    // ToString the argument like encodeURIComponent does, but keep UTF-16
    // units so lone surrogates can raise URIError instead of U+FFFD.
    let s = match &value {
        Value::String(s) => s.encode_utf16().collect::<Vec<u16>>(),
        Value::Object(_) => match string_units(&value) {
            Some(u) => u,
            None => js_to_string(&value).encode_utf16().collect(),
        },
        _ => js_to_string(&value).encode_utf16().collect(),
    };
    if lone_surrogate(&s) {
        return Err("URIError: URI malformed".into());
    }
    // Decode units to chars (all pairs valid now).
    let text = String::from_utf16_lossy(&s);
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    Ok(Value::String(out))
}

fn encode_uri_str_unreserved(s: &str) -> Result<String, String> {
    // Same as escape_uri's inner loop for an already-string segment.
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    Ok(out)
}

// ---------- JS object model helpers ----------

/// Canonical array-index key check ("0".."4294967294", no leading zeros).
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

/// `Object.entries` / own-property enumeration order: canonical index keys
/// ascending, then the rest in insertion order.
fn ordered_entries(map: &Map<String, Value>) -> Vec<(String, Value)> {
    let mut indexed: Vec<(u64, String, Value)> = Vec::new();
    let mut rest: Vec<(String, Value)> = Vec::new();
    for (k, v) in map {
        if is_array_index(k) {
            indexed.push((k.parse().unwrap_or(0), k.clone(), v.clone()));
        } else {
            rest.push((k.clone(), v.clone()));
        }
    }
    indexed.sort_by_key(|(n, _, _)| *n);
    indexed
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(rest)
        .collect()
}

/// Own enumerable string-keyed props of `v` in enumeration order — the
/// `{...v}` object-spread result. Strings/arrays/TypedArrays contribute
/// index props; Map/Set/Date/primitives contribute none.
fn spread_props(v: &Value) -> Vec<(String, Value)> {
    match v {
        Value::Null => Vec::new(),
        Value::Object(_) => {
            if let Some(units) = string_units(v) {
                return units
                    .iter()
                    .enumerate()
                    .map(|(i, &u)| (i.to_string(), js_bridge::js::utf16_string(&[u])))
                    .collect();
            }
            if let Some(bytes) = marker(v, "$bytes").and_then(|b| b.as_array()) {
                return bytes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, n)| n.as_u64().map(|b| (i.to_string(), Value::from(b))))
                    .collect();
            }
            if marker(v, "$map").is_some()
                || marker(v, "$set").is_some()
                || marker(v, "$date").is_some()
                || marker(v, "$num").is_some()
                || marker(v, "$undefined").is_some()
            {
                return Vec::new();
            }
            if let Some(o) = v.as_object() {
                return ordered_entries(o);
            }
            Vec::new()
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        Value::String(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), js_bridge::js::utf16_string(&[u])))
            .collect(),
        _ => Vec::new(),
    }
}

/// Position-preserving property insert (JS object literal semantics).
fn insert_prop(props: &mut Vec<(String, Value)>, key: &str, value: Value) {
    if let Some(slot) = props.iter_mut().find(|(k, _)| k == key) {
        slot.1 = value;
    } else {
        props.push((key.to_string(), value));
    }
}

fn value_is_nullish(v: &Value) -> bool {
    matches!(v, Value::Null) || is_undef(v)
}

// ---------- minimal WHATWG URL subset ----------

struct UrlParts {
    host: String,
    pathname: String,
    search: String,
}

fn is_special_scheme(s: &str) -> bool {
    matches!(s, "http" | "https" | "ws" | "wss" | "ftp" | "file")
}

fn default_port(scheme: &str) -> Option<u16> {
    Some(match scheme {
        "http" | "ws" => 80,
        "https" | "wss" => 443,
        "ftp" => 21,
        _ => return None,
    })
}

/// WHATWG `new URL` subset: scheme, //authority (userinfo, host, port),
/// path with dot-segment resolution and path percent-encoding, query,
/// fragment. Throws `TypeError: Invalid URL` on parse failure.
fn parse_url(raw: &str) -> Result<UrlParts, String> {
    let invalid = || "TypeError: Invalid URL".to_string();
    // scheme
    let colon = raw.find(':').ok_or_else(invalid)?;
    let scheme = &raw[..colon];
    if scheme.is_empty()
        || !scheme
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic())
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return Err(invalid());
    }
    let scheme_lower = scheme.to_ascii_lowercase();
    let special = is_special_scheme(&scheme_lower);
    let normalized;
    let normalized2;
    let mut rest = &raw[colon + 1..];
    if special {
        // backslash is a path separator for special schemes
        normalized = rest.replace('\\', "/");
        rest = &normalized;
        // special schemes allow omitted slashes: "http:host" → "//host"
        if !rest.starts_with('/') && !rest.starts_with('?') && !rest.starts_with('#') {
            normalized2 = format!("//{rest}");
            rest = &normalized2;
        }
    }

    let mut authority_end = rest.len();
    let scan_from = if rest.starts_with("//") { 2 } else { 0 };
    for (i, c) in rest[scan_from..].char_indices() {
        if matches!(c, '/' | '?' | '#') {
            authority_end = scan_from + i;
            break;
        }
    }
    let has_authority = rest.starts_with("//");
    let (host, path_query) = if has_authority {
        let auth = &rest[2..authority_end];
        // userinfo: everything up to the LAST '@'
        let hostport = match auth.rfind('@') {
            Some(i) => &auth[i + 1..],
            None => auth,
        };
        // split host / port
        let (hostname, port_str) = if let Some(lb) = hostport.find('[') {
            // IPv6 literal
            let rb = hostport[lb..]
                .find(']')
                .map(|i| lb + i)
                .ok_or_else(invalid)?;
            let host_part = &hostport[..=rb];
            let after = &hostport[rb + 1..];
            let ps = if let Some(stripped) = after.strip_prefix(':') {
                stripped
            } else if after.is_empty() {
                ""
            } else {
                return Err(invalid());
            };
            (host_part.to_string(), ps.to_string())
        } else {
            match hostport.find(':') {
                Some(i) => (hostport[..i].to_string(), hostport[i + 1..].to_string()),
                None => (hostport.to_string(), String::new()),
            }
        };
        if hostname.is_empty() && special {
            return Err(invalid());
        }
        // port validation
        let mut host_out = if special {
            hostname.to_lowercase()
        } else {
            hostname.clone()
        };
        if !port_str.is_empty() {
            if !port_str.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid());
            }
            let port: u32 = port_str.parse().map_err(|_| invalid())?;
            if port > 65535 {
                return Err(invalid());
            }
            if default_port(&scheme_lower) != Some(port as u16) {
                host_out = format!("{host_out}:{port_str}");
            }
        }
        (host_out, &rest[authority_end..])
    } else {
        (String::new(), rest)
    };

    // cut fragment
    let no_frag = match path_query.find('#') {
        Some(i) => &path_query[..i],
        None => path_query,
    };
    // path vs query
    let (path_raw, search) = match no_frag.find('?') {
        Some(i) => {
            let q = &no_frag[i + 1..];
            let s = if q.is_empty() {
                String::new()
            } else {
                format!("?{q}")
            };
            (&no_frag[..i], s)
        }
        None => (no_frag, String::new()),
    };

    // path: ensure leading '/', resolve dot segments, percent-encode
    let mut path = if path_raw.is_empty() {
        "/".to_string()
    } else {
        if path_raw.starts_with('/') {
            path_raw.to_string()
        } else {
            format!("/{path_raw}")
        }
    };
    // dot-segment removal (RFC 3986 §5.2.4) on '/'-separated segments
    let trailing_slash = path.ends_with('/') && path.len() > 1;
    let mut out_segs: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "." => {}
            ".." => {
                out_segs.pop();
            }
            s => out_segs.push(s),
        }
    }
    let mut resolved = out_segs.join("/");
    if !resolved.starts_with('/') {
        resolved = format!("/{resolved}");
    }
    if trailing_slash && !resolved.ends_with('/') {
        resolved.push('/');
    }
    path = resolved;
    // percent-encode the path (C0, >0x7E, space, " # < > ? ` { })
    let mut enc = String::new();
    for c in path.chars() {
        let code = c as u32;
        let needs = code <= 0x20
            || code > 0x7E
            || matches!(c, '"' | '#' | '<' | '>' | '?' | '`' | '{' | '}');
        if needs {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).as_bytes() {
                enc.push_str(&format!("%{b:02X}"));
            }
        } else {
            enc.push(c);
        }
    }
    Ok(UrlParts {
        host,
        pathname: enc,
        search,
    })
}

// ---------- SigV4 ----------

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).unwrap_or_else(|_| unreachable!());
    m.update(data);
    m.finalize().into_bytes().to_vec()
}

/// `crypto.createHash("sha256").update(payload ?? "", "utf8")`.
fn hash_update_bytes(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Null => Ok(Vec::new()),
        Value::String(s) => Ok(s.clone().into_bytes()),
        Value::Object(_) => {
            if let Some(units) = string_units(v) {
                let s = String::from_utf16_lossy(&units);
                Ok(s.into_bytes())
            } else if let Some(b) = marker(v, "$bytes").and_then(|b| b.as_array()) {
                Ok(b.iter()
                    .filter_map(|n| n.as_u64().map(|x| x as u8))
                    .collect())
            } else {
                Err(hash_update_type_error(v))
            }
        }
        _ => Err(hash_update_type_error(v)),
    }
}

fn hash_update_type_error(v: &Value) -> String {
    let desc = match v {
        Value::Number(n) => format!(
            "type number ({})",
            js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
        ),
        Value::Bool(b) => format!("type boolean ({b})"),
        Value::Array(_) => "an instance of Array".to_string(),
        Value::Object(_) => {
            if marker(v, "$map").is_some() {
                "an instance of Map".to_string()
            } else if marker(v, "$set").is_some() {
                "an instance of Set".to_string()
            } else if marker(v, "$date").is_some() {
                "an instance of Date".to_string()
            } else if let Some(f) = js_bridge::js::as_number(v) {
                format!("type number ({})", js_bridge::js::number_to_string(f))
            } else {
                "an instance of Object".to_string()
            }
        }
        _ => "an instance of Object".to_string(),
    };
    format!(
        "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView. Received {desc}"
    )
}

/// JS `toLowerCase` — full Unicode mapping, close enough via Rust.
fn js_lower(s: &str) -> String {
    s.to_lowercase()
}

/// `String(value).trim().replace(/\s+/g, " ")` for header values.
fn header_value_string(v: &Value) -> String {
    let s = js_to_string(v);
    let t = js_trim(&s);
    // collapse JS-whitespace runs to a single ASCII space
    let mut out = String::with_capacity(t.len());
    let mut in_ws = false;
    for c in t.chars() {
        if is_js_trim(c) {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(c);
            in_ws = false;
        }
    }
    out
}

/// UTF-16 code-unit comparison like JS `<` on strings.
fn utf16_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let au: Vec<u16> = a.encode_utf16().collect();
    let bu: Vec<u16> = b.encode_utf16().collect();
    au.cmp(&bu)
}

/// `canonicalizeHeaders` — returns (canonicalHeaders, signedHeaders).
fn canonicalize_headers(props: &[(String, Value)]) -> (String, String) {
    let mut entries: Vec<(String, String)> = Vec::new();
    for (name, value) in ordered_entries_from_props(props) {
        if value_is_nullish(value) {
            continue;
        }
        entries.push((js_lower(name), header_value_string(value)));
    }
    entries.sort_by(|a, b| utf16_cmp(&a.0, &b.0));
    let canonical = entries
        .iter()
        .map(|(n, v)| format!("{n}:{v}\n"))
        .collect::<String>();
    let signed = entries
        .iter()
        .map(|(n, _)| n.clone())
        .collect::<Vec<_>>()
        .join(";");
    (canonical, signed)
}

fn ordered_entries_from_props(props: &[(String, Value)]) -> Vec<(&str, &Value)> {
    let mut indexed: Vec<(u64, &str, &Value)> = Vec::new();
    let mut rest: Vec<(&str, &Value)> = Vec::new();
    for (k, v) in props {
        if is_array_index(k) {
            indexed.push((k.parse().unwrap_or(0), k.as_str(), v));
        } else {
            rest.push((k.as_str(), v));
        }
    }
    indexed.sort_by_key(|(n, _, _)| *n);
    indexed
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(rest)
        .collect()
}

/// `formatSigningDate(date)` → (amzDate, dateStamp).
fn signing_date(date: &Value) -> Result<(String, String), String> {
    // Destructuring default `date = new Date()` applies only for undefined.
    let ms: i64 = if is_undef(date) {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    } else {
        match date {
            Value::Null => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'toISOString')".into(),
                );
            }
            Value::Object(_) => match marker(date, "$date").and_then(|d| d.as_str()) {
                Some("Invalid") | None if marker(date, "$date").is_some() => {
                    return Err("RangeError: Invalid time value".into());
                }
                Some(iso) => {
                    let dt = chrono::DateTime::parse_from_rfc3339(iso)
                        .map_err(|_| "RangeError: Invalid time value".to_string())?;
                    dt.timestamp_millis()
                }
                None => return Err("TypeError: date.toISOString is not a function".into()),
            },
            _ => return Err("TypeError: date.toISOString is not a function".into()),
        }
    };
    let dt = chrono::DateTime::from_timestamp_millis(ms)
        .ok_or_else(|| "RangeError: Invalid time value".to_string())?;
    let amz = dt.format("%Y%m%dT%H%M%SZ").to_string();
    Ok((amz.clone(), amz[..8].to_string()))
}

/// `canonicalPath(pathname, doubleEncodePath)`.
fn canonical_path(pathname: &str, double_encode: bool) -> Result<String, String> {
    if !double_encode {
        return Ok(if pathname.is_empty() {
            "/".to_string()
        } else {
            pathname.to_string()
        });
    }
    let joined = pathname
        .split('/')
        .map(encode_uri_str_unreserved)
        .collect::<Result<Vec<_>, _>>()?
        .join("/");
    Ok(if joined.is_empty() {
        "/".to_string()
    } else {
        joined
    })
}

/// Destructure `{method, url, headers = {}, body = "", region, service,
/// credentials, doubleEncodePath = true, date = new Date()}` from `arg0`.
fn destructure_arg(arg0: &Value) -> Result<Map<String, Value>, String> {
    match arg0 {
        Value::Null => Err(
            "TypeError: Cannot destructure property 'method' of 'object null' as it is null."
                .into(),
        ),
        v if is_undef(v) => Err(
            "TypeError: Cannot destructure property 'method' of 'undefined' as it is undefined."
                .into(),
        ),
        Value::Object(o) => {
            // plain object or marker — treat as property bag; markers have no
            // relevant keys so all props come back undefined.
            Ok(o.clone())
        }
        _ => Ok(Map::new()),
    }
}

fn get_prop<'a>(m: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    m.get(key)
}

/// Port of `signAwsRequest` (`awsSigv4.js:96`). Error precedence follows the
/// source: destructure → credentials → URL → query guard → date → body hash →
/// headers → `method.toUpperCase()` → `canonicalPath`.
pub fn sign_aws_request(arg0: Value) -> Result<Value, String> {
    let props = destructure_arg(&arg0)?;

    // credentials || {} then destructure; checked before the URL parse.
    let creds_v = get_prop(&props, "credentials")
        .cloned()
        .unwrap_or(Value::Null);
    let creds_map: Map<String, Value> = if truthy(&creds_v) {
        match &creds_v {
            Value::Object(o) => o.clone(),
            _ => Map::new(),
        }
    } else {
        Map::new()
    };
    let access_key = creds_map.get("accessKeyId");
    let secret_key = creds_map.get("secretAccessKey");
    let session_token = creds_map.get("sessionToken").cloned();
    let ak_falsy = access_key.is_none_or(|v| !truthy(v));
    let sk_falsy = secret_key.is_none_or(|v| !truthy(v));
    if ak_falsy || sk_falsy {
        return Err("Error: AWS SigV4 requires both accessKeyId and secretAccessKey".into());
    }
    let access_key_s = js_to_string(access_key.unwrap_or(&Value::Null));
    let secret_key_s = js_to_string(secret_key.unwrap_or(&Value::Null));

    let url_v = get_prop(&props, "url").cloned().unwrap_or(Value::Null);
    let url_s = if is_undef(&url_v) {
        // `new URL(undefined)` → ToString → "undefined" → Invalid URL
        "undefined".to_string()
    } else {
        js_to_string(&url_v)
    };
    let parts = parse_url(&url_s)?;
    if !parts.search.is_empty() {
        // JSON.stringify(parsed.search)
        let quoted = serde_json::to_string(&parts.search).unwrap_or_default();
        return Err(format!(
            "Error: AWS SigV4 signing does not support query strings (got {quoted}). Move the parameters into the request body, or add proper query canonicalisation first."
        ));
    }

    // `date = new Date()` default applies when the prop is absent or undefined.
    let date_v = get_prop(&props, "date")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let (amz_date, date_stamp) = signing_date(&date_v)?;

    // body = "" default; `sha256Hex(body)` → `payload ?? ""`.
    let body_v = get_prop(&props, "body").cloned().unwrap_or(Value::Null);
    let body_v = if is_undef(&body_v) {
        Value::String(String::new())
    } else {
        body_v
    };
    let payload = if value_is_nullish(&body_v) {
        Vec::new()
    } else {
        hash_update_bytes(&body_v)?
    };
    let payload_hash = sha256_hex(&payload);

    // headers = {} default (undefined only); {...headers, host, x-amz-date, token?}
    let headers_v = get_prop(&props, "headers").cloned().unwrap_or(Value::Null);
    let headers_v = if is_undef(&headers_v) {
        Value::Object(Map::new())
    } else {
        headers_v
    };
    let mut hprops = spread_props(&headers_v);
    insert_prop(&mut hprops, "host", Value::String(parts.host.clone()));
    insert_prop(&mut hprops, SIGV4.3, Value::String(amz_date.clone()));
    if let Some(st) = &session_token
        && truthy(st)
    {
        insert_prop(&mut hprops, SIGV4.4, st.clone());
    }

    let (canonical_headers, signed_headers) = canonicalize_headers(&hprops);

    // `method.toUpperCase()` — evaluated when the canonicalRequest array is
    // built, i.e. after credentials/URL/date/body/headers all succeeded.
    let method_upper = match get_prop(&props, "method") {
        None => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'toUpperCase')".into(),
            );
        }
        Some(v) if is_undef(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'toUpperCase')".into(),
            );
        }
        Some(Value::Null) => {
            return Err("TypeError: Cannot read properties of null (reading 'toUpperCase')".into());
        }
        Some(Value::String(s)) => s.to_uppercase(),
        Some(Value::Object(_)) => match get_prop(&props, "method").and_then(string_units) {
            Some(u) => String::from_utf16_lossy(&u).to_uppercase(),
            None => return Err("TypeError: method.toUpperCase is not a function".into()),
        },
        Some(_) => return Err("TypeError: method.toUpperCase is not a function".into()),
    };

    let double_encode = match get_prop(&props, "doubleEncodePath") {
        Some(v) if !is_undef(v) => truthy(v),
        _ => true,
    };
    let canon_path = canonical_path(&parts.pathname, double_encode)?;

    let undef = js_bridge::js::undefined();
    let region_s = js_to_string(get_prop(&props, "region").unwrap_or(&undef));
    let service_s = js_to_string(get_prop(&props, "service").unwrap_or(&undef));

    let canonical_request = [
        method_upper,
        canon_path,
        String::new(),
        canonical_headers,
        signed_headers.clone(),
        payload_hash,
    ]
    .join("\n");

    let credential_scope = format!("{date_stamp}/{region_s}/{service_s}/{}", SIGV4.1);
    let string_to_sign = [
        SIGV4.0.to_string(),
        amz_date,
        credential_scope.clone(),
        sha256_hex(canonical_request.as_bytes()),
    ]
    .join("\n");

    let mut key = format!("{}{secret_key_s}", SIGV4.2).into_bytes();
    for part in [
        date_stamp.as_str(),
        region_s.as_str(),
        service_s.as_str(),
        SIGV4.1,
    ] {
        key = hmac_sha256(&key, part.as_bytes());
    }
    let signature = hmac_sha256(&key, string_to_sign.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

    let authorization = format!(
        "{} Credential={}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}",
        SIGV4.0, access_key_s
    );

    // {...headersToSign, Authorization} — position-preserving.
    insert_prop(&mut hprops, "Authorization", Value::String(authorization));
    let mut out = Map::new();
    for (k, v) in ordered_entries_from_props(&hprops) {
        out.insert(k.to_string(), v.clone());
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape() {
        assert_eq!(
            escape_uri(Value::String("a!b'c(d)e*f".into())).unwrap(),
            Value::String("a%21b%27c%28d%29e%2Af".into())
        );
        assert_eq!(
            escape_uri(Value::String("us.anthropic.claude-sonnet-4-v1:0".into())).unwrap(),
            Value::String("us.anthropic.claude-sonnet-4-v1%3A0".into())
        );
    }

    #[test]
    fn sign_deterministic() {
        let arg = serde_json::json!({
            "method": "post",
            "url": "https://bedrock-runtime.us-east-1.amazonaws.com/model/us.anthropic.claude-sonnet-4-20250514-v1:0/converse-stream",
            "headers": {"content-type": "application/json"},
            "body": "{}",
            "region": "us-east-1",
            "service": "bedrock",
            "credentials": {"accessKeyId": "AKID", "secretAccessKey": "SECRET"},
            "date": {"$date": "2024-01-02T03:04:05.678Z"}
        });
        let out = sign_aws_request(arg).unwrap();
        let auth = out["Authorization"].as_str().unwrap();
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AKID/"));
        assert!(auth.contains("SignedHeaders=content-type;host;x-amz-date"));
        assert_eq!(out["x-amz-date"], Value::String("20240102T030405Z".into()));
    }
}
