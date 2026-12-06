//! The Rust port of `open-sse/executors/chatgpt-web/firstParty.js` — the pure
//! slice: first-party module-contract discovery (regexes over the webpack
//! chunk source), asset URL candidate collection/extraction, bridge-load
//! failure description, and `directModel`. The page-evaluate/fetch/browser
//! orchestration (`executeChatGptWebFirstPartyTurn`, `ensureFirstPartyBridge`,
//! `collectBridgeFailureSignals`, `abortChatGptWebFirstPartyTurn`) stays JS.
//!
//! Fidelity notes:
//! - JS strings cross as `Value` with `$utf16`/`$num`/`$undefined` markers;
//!   helpers below reproduce `typeof`, property access TypeErrors, `String()`
//!   and `Number()` coercion and SameValueZero dedupe.
//! - `new URL` is approximated by a WHATWG-lite parser covering absolute
//!   http(s) URLs, authority, default ports and `./name.js` dot-segment
//!   resolution. IDN/punycode, userinfo in `toString`, and exotic schemes are
//!   out of scope (documented divergence; unreachable for chatgpt.com assets).
//! - The four contract regexes are the JS originals with `\w` expanded to the
//!   ASCII class `[A-Za-z0-9_$]` (JS `\w` is ASCII-only; Rust regex `\w` is
//!   Unicode-aware).

#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use std::sync::LazyLock;

// ---- JS value helpers ---------------------------------------------------------

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `typeof` over the wire representation.
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if marker(v, "$undefined").is_some() {
                "undefined"
            } else if marker(v, "$num").is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$utf16").is_some() {
                "string"
            } else {
                "object"
            }
        }
    }
}

/// Property read `v[key]` with V8's null/undefined TypeError. Arrays and
/// primitives box to `undefined` for named keys (arrays only carry `length`,
/// handled by callers that need it).
fn prop<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match js_typeof(v) {
        "undefined" => {
            return Err(format!(
                "TypeError: Cannot read properties of undefined (reading '{key}')"
            ));
        }
        "object" if v.is_null() => {
            return Err(format!(
                "TypeError: Cannot read properties of null (reading '{key}')"
            ));
        }
        _ => {}
    }
    Ok(v.as_object().and_then(|o| o.get(key)))
}

fn prop_or_undefined(v: &Value, key: &str) -> Result<Value, String> {
    Ok(prop(v, key)?.cloned().unwrap_or_else(js_bridge::js::undefined))
}

/// JS string content of a value that is a string (`typeof` checked by caller).
fn js_string(v: &Value) -> String {
    match js_bridge::js::string_units(v) {
        Some(units) => String::from_utf16_lossy(&units),
        None => String::new(),
    }
}

/// JS `String(value)` coercion (primitives + arrays + plain objects).
fn js_to_string(v: &Value) -> String {
    match js_typeof(v) {
        "string" => js_string(v),
        "number" => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        "boolean" => match v {
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        },
        "undefined" => "undefined".into(),
        "bigint" => marker(v, "$bigint")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        "object" => {
            if v.is_null() {
                "null".into()
            } else if let Value::Array(items) = v {
                // Array.prototype.join(","): null/undefined -> "".
                items
                    .iter()
                    .map(|x| match js_typeof(x) {
                        "undefined" => String::new(),
                        "object" if x.is_null() => String::new(),
                        _ => js_to_string(x),
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else if marker(v, "$date").is_some() {
                marker(v, "$date")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string()
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                // Typed arrays stringify like Array.prototype.join(",").
                let items = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                items
                    .iter()
                    .map(|x| {
                        js_bridge::js::as_number(x)
                            .map(js_bridge::js::number_to_string)
                            .unwrap_or_default()
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                "[object Object]".into()
            }
        }
        _ => String::new(),
    }
}

/// JS `Number(string)`.
fn js_parse_number_text(text: &str) -> f64 {
    let t = text.trim_matches(|c: char| {
        matches!(
            c,
            '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
                | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    });
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let (sign, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let sign_f = |v: f64| if sign { -v } else { v };
    // JS numeric grammar guard: Rust's f64 parse accepts "inf"/"NaN" spellings
    // JS rejects, so only feed it JS-shaped input.
    if let Some(h) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        if h.is_empty() || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return f64::NAN;
        }
        return i64::from_str_radix(h, 16)
            .map(|v| sign_f(v as f64))
            .unwrap_or(f64::NAN);
    }
    if let Some(b) = rest.strip_prefix("0b").or_else(|| rest.strip_prefix("0B")) {
        if b.is_empty() || !b.chars().all(|c| c == '0' || c == '1') {
            return f64::NAN;
        }
        return i64::from_str_radix(b, 2)
            .map(|v| sign_f(v as f64))
            .unwrap_or(f64::NAN);
    }
    if let Some(o) = rest.strip_prefix("0o").or_else(|| rest.strip_prefix("0O")) {
        if o.is_empty() || !o.chars().all(|c| ('0'..='7').contains(&c)) {
            return f64::NAN;
        }
        return i64::from_str_radix(o, 8)
            .map(|v| sign_f(v as f64))
            .unwrap_or(f64::NAN);
    }
    if rest.is_empty()
        || !rest
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'))
    {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// JS `ToNumber(value)` for the `effortIndex > 0` comparison.
fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "undefined" => f64::NAN,
        "number" => js_bridge::js::as_number(v).unwrap_or(f64::NAN),
        "string" => js_parse_number_text(&js_string(v)),
        "boolean" => f64::from(matches!(v, Value::Bool(true))),
        "bigint" => f64::NAN, // ToNumber(BigInt) throws in JS; unreachable in cases
        "object" => {
            if v.is_null() {
                0.0
            } else if matches!(v, Value::Array(_)) {
                js_parse_number_text(&js_to_string(v))
            } else {
                // "[object X]" -> NaN for plain objects/Map/Set/typed arrays.
                f64::NAN
            }
        }
        _ => f64::NAN,
    }
}

/// JS `a > b`.
fn js_gt(a: Option<&Value>, b: f64) -> bool {
    let x = a.map(js_to_number).unwrap_or(f64::NAN);
    x > b
}

fn js_strict_eq_4(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Number(n)) => n.as_f64() == Some(4.0),
        Some(o) if marker(o, "$num").is_some() => js_bridge::js::as_number(o) == Some(4.0),
        _ => false,
    }
}

fn string_eq(a: Option<&Value>, b: &str) -> bool {
    match a {
        Some(v) => js_typeof(v) == "string" && js_string(v) == b,
        None => false,
    }
}

// ---- WHATWG-lite URL ----------------------------------------------------------

struct Url {
    scheme: String,
    special: bool,
    host: String,
    port: Option<u16>,
    path: String, // starts with '/' for authority URLs
    query: Option<String>,
    fragment: Option<String>,
    has_authority: bool,
}

fn is_special_scheme(s: &str) -> bool {
    matches!(s, "http" | "https" | "ws" | "wss" | "ftp" | "file")
}

fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "http" | "ws" => Some(80),
        "https" | "wss" => Some(443),
        "ftp" => Some(21),
        _ => None,
    }
}

fn url_err() -> String {
    "TypeError: Invalid URL".to_string()
}

/// `new URL(input)` — absolute URLs only. Err mirrors the JS throw callers
/// wrap in their own error or catch.
fn url_parse(input: &str) -> Result<Url, String> {
    // Strip ASCII tab/LF/CR anywhere, then leading/trailing C0+space.
    let cleaned: String = input
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let trimmed = cleaned.trim_matches(|c: char| c <= ' ');
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    if bytes.is_empty() || !bytes[0].is_ascii_alphabetic() {
        return Err(url_err());
    }
    i += 1;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'+' | b'-' | b'.'))
    {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b':' {
        return Err(url_err());
    }
    let scheme = trimmed[..i].to_ascii_lowercase();
    let special = is_special_scheme(&scheme);
    let after_scheme = &trimmed[i + 1..];
    // WHATWG treats '\\' as '/' for special schemes.
    let owned;
    let rest: &str = if special && after_scheme.contains('\\') {
        owned = after_scheme.replace('\\', "/");
        &owned
    } else {
        after_scheme
    };

    let (before_frag, fragment) = match rest.find('#') {
        Some(p) => (&rest[..p], Some(rest[p + 1..].to_string())),
        None => (rest, None),
    };
    let (before_query, query) = match before_frag.find('?') {
        Some(p) => (&before_frag[..p], Some(before_frag[p + 1..].to_string())),
        None => (before_frag, None),
    };
    let mut tail = before_query;

    let mut has_authority = false;
    if special {
        // Special schemes tolerate missing/extra slashes before the authority.
        tail = tail.trim_start_matches('/');
        has_authority = true;
    } else if let Some(after) = tail.strip_prefix("//") {
        has_authority = true;
        tail = after;
    }

    let mut host = String::new();
    let mut port: Option<u16> = None;
    let mut userinfo = String::new();
    let mut auth_path: Option<String> = None;

    if has_authority {
        let (authority, p) = match tail.find('/') {
            Some(p) => (&tail[..p], tail[p..].to_string()),
            None => (tail, "/".to_string()),
        };
        auth_path = Some(if p.is_empty() { "/".into() } else { p });
        // userinfo@host — split at the LAST '@'.
        let hostport = match authority.rfind('@') {
            Some(at) => {
                userinfo = authority[..at].to_string();
                &authority[at + 1..]
            }
            None => authority,
        };
        let _ = userinfo; // kept for fidelity; toString drops it (documented)
        if hostport.starts_with('[') {
            match hostport.find(']') {
                Some(close) => {
                    host = hostport[..=close].to_string();
                    let after = &hostport[close + 1..];
                    if let Some(ps) = after.strip_prefix(':') {
                        port = parse_port(ps)?;
                    } else if !after.is_empty() {
                        return Err(url_err());
                    }
                }
                None => return Err(url_err()),
            }
        } else if let Some(colon) = hostport.rfind(':') {
            host = hostport[..colon].to_string();
            port = parse_port(&hostport[colon + 1..])?;
        } else {
            host = hostport.to_string();
        }
        if special {
            host = host.to_ascii_lowercase();
        }
        if host.is_empty() && special && scheme != "file" {
            return Err(url_err());
        }
    }
    let path = match auth_path {
        Some(p) => p,
        // Opaque path (non-special scheme without //).
        None => tail.to_string(),
    };

    Ok(Url {
        scheme,
        special,
        host,
        port,
        path,
        query,
        fragment,
        has_authority,
    })
}

fn parse_port(s: &str) -> Result<Option<u16>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(url_err());
    }
    let n: u64 = s.parse().map_err(|_| url_err())?;
    if n > 65535 {
        return Err(url_err());
    }
    Ok(Some(n as u16))
}

fn url_origin(u: &Url) -> String {
    if !u.special || !u.has_authority || u.host.is_empty() {
        return "null".into();
    }
    let mut o = format!("{}://{}", u.scheme, u.host);
    if let Some(p) = u.port
        && Some(p) != default_port(&u.scheme)
    {
        o.push_str(&format!(":{p}"));
    }
    o
}

/// `url.toString()` — scheme://host[:port]path[?query][#fragment] with loose
/// path percent-encoding (inputs here are already URL-safe).
fn url_to_string(u: &Url) -> String {
    let mut s = format!("{}:", u.scheme);
    if u.has_authority {
        s.push_str("//");
        s.push_str(&u.host);
        if let Some(p) = u.port
            && Some(p) != default_port(&u.scheme)
        {
            s.push_str(&format!(":{p}"));
        }
    }
    if u.has_authority || !u.path.is_empty() {
        let chars: Vec<char> = u.path.chars().collect();
        for (idx, c) in chars.iter().enumerate() {
            if *c == '%' {
                let hex: String = chars
                    .get(idx + 1..idx + 3)
                    .map(|w| w.iter().collect())
                    .unwrap_or_default();
                if hex.len() == 2 && hex.chars().all(|h| h.is_ascii_hexdigit()) {
                    s.push('%');
                } else {
                    s.push_str("%25");
                }
                continue;
            }
            let keep = c.is_ascii() && !matches!(c, ' ' | '"' | '<' | '>' | '`' | '{' | '}');
            if keep {
                s.push(*c);
            } else {
                let mut buf = [0u8; 4];
                for b in c.encode_utf8(&mut buf).as_bytes() {
                    s.push_str(&format!("%{b:02X}"));
                }
            }
        }
    }
    if let Some(q) = &u.query {
        s.push('?');
        s.push_str(q);
    }
    if let Some(f) = &u.fragment {
        s.push('#');
        s.push_str(f);
    }
    s
}

/// `new URL("./name.js", base)` — only the `./x` form this module produces.
fn url_resolve_dot(base: &Url, rel: &str) -> Result<Url, String> {
    debug_assert!(rel.starts_with("./"));
    let base_dir = match base.path.rfind('/') {
        Some(i) => &base.path[..=i],
        None => "/",
    };
    let merged = format!("{}{}", base_dir, rel);
    // Remove "." and ".." segments (the only ones "./name.js" can produce).
    let mut out: Vec<&str> = Vec::new();
    for seg in merged.split('/') {
        match seg {
            "." => {}
            ".." => {
                out.pop();
            }
            s => out.push(s),
        }
    }
    let joined = out.join("/");
    let path = if joined.starts_with('/') {
        joined
    } else {
        format!("/{joined}")
    };
    Ok(Url {
        scheme: base.scheme.clone(),
        special: base.special,
        host: base.host.clone(),
        port: base.port,
        path,
        query: None,
        fragment: None,
        has_authority: base.has_authority,
    })
}

/// `CHATGPT_ASSET_PATH_RE` on a URL pathname:
/// `^\/(cdn|unauth-mweb|auth-mweb)\/(assets|scripts)\/[A-Za-z0-9._-]+\.js$`
fn is_chatgpt_asset_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    let Some(i) = rest.find('/') else {
        return false;
    };
    if !matches!(&rest[..i], "cdn" | "unauth-mweb" | "auth-mweb") {
        return false;
    }
    let rest2 = &rest[i + 1..];
    let Some(j) = rest2.find('/') else {
        return false;
    };
    if !matches!(&rest2[..j], "assets" | "scripts") {
        return false;
    }
    let file = &rest2[j + 1..];
    if file.contains('/') || !file.ends_with(".js") {
        return false;
    }
    let prefix = &file[..file.len() - 3];
    !prefix.is_empty()
        && prefix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

// ---- contract regexes ---------------------------------------------------------

macro_rules! rx {
    ($p:expr) => {
        LazyLock::new(|| regex::Regex::new($p).expect("static regex"))
    };
}

static RE_FINALIZE: LazyLock<regex::Regex> = rx!(
    r"function ([A-Za-z_$][A-Za-z0-9_$]*)\(e=!1,t=`none`(?:,n=[A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z_$][A-Za-z0-9_$]*)?)?\)\{return [A-Za-z_$][A-Za-z0-9_$]*\(`finalized`,e,t(?:,n)?\)\}"
);
static RE_ENFORCEMENT: LazyLock<regex::Regex> = rx!(
    r"Promise\.all\(\[([A-Za-z_$][A-Za-z0-9_$]*)\.getEnforcementToken\(t,\{forceSync:!0\}\),([A-Za-z_$][A-Za-z0-9_$]*)\.getEnforcementToken\(t\)\]\)"
);
static RE_REQUEST_CLIENT: LazyLock<regex::Regex> =
    rx!(r"([A-Za-z_$][A-Za-z0-9_$]*)\.safePost\(`\/sentinel\/chat-requirements\/prepare`");
static RE_HEADER_BUILDER: LazyLock<regex::Regex> = rx!(
    r"function ([A-Za-z_$][A-Za-z0-9_$]*)\(e,t,n,r,i,a\)\{let o=\{\};return e\?\.token\?o\[`OpenAI-Sentinel-Chat-Requirements-Token`\]"
);

fn cap1(re: &regex::Regex, hay: &str) -> Option<String> {
    re.captures(hay)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// `exportedName(source, localName)` — scans the text after the LAST
/// `export{` for `(?:^|,)localName as IDENT` and returns the export name.
fn exported_name(source: &str, local_name: &str) -> Option<String> {
    let pos = source.rfind("export{")?;
    let block = &source[pos + "export{".len()..];
    let is_ident_start = |c: char| c.is_ascii_alphabetic() || c == '_' || c == '$';
    let is_ident = |c: char| is_ident_start(c) || c.is_ascii_digit();
    let check = |start: usize| -> Option<String> {
        let rest = block.get(start..)?;
        let rest = rest.strip_prefix(local_name)?;
        let rest = rest.strip_prefix(" as ")?;
        let mut chars = rest.char_indices();
        let (_, c0) = chars.next()?;
        if !is_ident_start(c0) {
            return None;
        }
        let mut end = c0.len_utf8();
        for (i, c) in chars {
            if is_ident(c) {
                end = i + c.len_utf8();
            } else {
                break;
            }
        }
        Some(rest[..end].to_string())
    };
    // `(?:^|,)` — position 0 via `^`, then every ',' position + 1, in order.
    if let Some(r) = check(0) {
        return Some(r);
    }
    for (j, b) in block.bytes().enumerate() {
        if b == b','
            && let Some(r) = check(j + 1)
        {
            return Some(r);
        }
    }
    None
}

// ---- ports ---------------------------------------------------------------------

/// Port of `parseChatGptWebFirstPartyModuleContract`
/// (`open-sse/executors/chatgpt-web/firstParty.js:47`).
pub fn parse_chat_gpt_web_first_party_module_contract(source: Value) -> Result<Value, String> {
    // `source.match(...)` — only strings have .match; nullish/other types
    // raise their own TypeErrors.
    if js_typeof(&source) != "string" {
        return Err(match js_typeof(&source) {
            "undefined" => {
                "TypeError: Cannot read properties of undefined (reading 'match')".into()
            }
            "object" if source.is_null() => {
                "TypeError: Cannot read properties of null (reading 'match')".into()
            }
            _ => "TypeError: source.match is not a function".into(),
        });
    }
    let text = js_string(&source);

    let finalize_local = cap1(&RE_FINALIZE, &text);
    let enforcement = RE_ENFORCEMENT.captures(&text);
    let proof_local = enforcement
        .as_ref()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string());
    let turnstile_local = enforcement
        .as_ref()
        .and_then(|c| c.get(2))
        .map(|m| m.as_str().to_string());
    let request_client_local = cap1(&RE_REQUEST_CLIENT, &text);
    let header_builder_local = cap1(&RE_HEADER_BUILDER, &text);

    if finalize_local.is_none()
        || proof_local.is_none()
        || turnstile_local.is_none()
        || request_client_local.is_none()
        || header_builder_local.is_none()
    {
        return Err("Error: ChatGPT Web first-party module contract was not found".to_string());
    }

    let contract = [
        (
            "finalizeRequirements",
            exported_name(&text, finalize_local.as_deref().unwrap_or("")),
        ),
        (
            "proofManager",
            exported_name(&text, proof_local.as_deref().unwrap_or("")),
        ),
        (
            "turnstileManager",
            exported_name(&text, turnstile_local.as_deref().unwrap_or("")),
        ),
        (
            "requestClient",
            exported_name(&text, request_client_local.as_deref().unwrap_or("")),
        ),
        (
            "buildSentinelHeaders",
            exported_name(&text, header_builder_local.as_deref().unwrap_or("")),
        ),
    ];
    if contract.iter().any(|(_, v)| v.is_none()) {
        return Err(
            "Error: ChatGPT Web first-party module contract exports were not found".to_string(),
        );
    }
    let mut out = Map::new();
    for (k, v) in contract {
        out.insert(k.to_string(), Value::String(v.unwrap_or_default()));
    }
    Ok(Value::Object(out))
}

/// SameValueZero dedupe key: primitives compare by value; objects/arrays
/// dedupe by identity, which cannot occur over the JSON wire — each element
/// is distinct, so they get unique keys and never dedupe.
fn svz_key(v: &Value, unique: &mut u64) -> String {
    match js_typeof(v) {
        "string" => format!("s:{}", js_string(v)),
        "number" => {
            let n = js_bridge::js::as_number(v).unwrap_or(f64::NAN);
            if n.is_nan() {
                "n:NaN".into()
            } else if n == 0.0 {
                "n:0".into()
            } else {
                format!("n:{}", js_bridge::js::number_to_string(n))
            }
        }
        "boolean" => format!("b:{}", matches!(v, Value::Bool(true))),
        "undefined" => "u".into(),
        "bigint" => format!("g:{}", js_to_string(v)),
        "object" => {
            if v.is_null() {
                "o:null".into()
            } else {
                *unique += 1;
                format!("o:{unique}")
            }
        }
        _ => {
            *unique += 1;
            format!("x:{unique}")
        }
    }
}

/// JS iteration of a value in `[...v]` position. Strings iterate code
/// points; Map/Set/typed-array markers iterate their contents.
fn js_iterable_items(v: &Value) -> Option<Vec<Value>> {
    match js_typeof(v) {
        "object" if matches!(v, Value::Array(_)) => Some(v.as_array().cloned().unwrap_or_default()),
        "string" => {
            let s = js_string(v);
            Some(s.chars().map(|c| Value::String(c.to_string())).collect())
        }
        "object" => {
            if let Some(m) = marker(v, "$map").and_then(Value::as_array) {
                // Map iterator yields [k, v] entry arrays.
                return Some(
                    m.iter()
                        .filter_map(|e| e.as_array().cloned())
                        .map(Value::Array)
                        .collect(),
                );
            }
            if let Some(s) = marker(v, "$set").and_then(Value::as_array) {
                return Some(s.clone());
            }
            if let Some(b) = marker(v, "$bytes").or_else(|| marker(v, "$buffer"))
                && let Some(items) = b.as_array()
            {
                return Some(items.clone());
            }
            None
        }
        _ => None,
    }
}

/// Port of `collectChatGptWebFirstPartyAssetCandidates`
/// (`open-sse/executors/chatgpt-web/firstParty.js:152`).
pub fn collect_chat_gpt_web_first_party_asset_candidates(
    resource_urls: Value,
    module_preload_urls: Value,
) -> Result<Value, String> {
    // `[...resourceUrls, ...modulePreloadUrls]` — evaluated left to right.
    let items1 = js_iterable_items(&resource_urls)
        .ok_or("TypeError: resourceUrls is not iterable".to_string())?;
    let items2 = js_iterable_items(&module_preload_urls)
        .ok_or("TypeError: modulePreloadUrls is not iterable".to_string())?;

    let mut seen = std::collections::HashSet::new();
    let mut unique = 0u64;
    let mut deduped: Vec<Value> = Vec::new();
    for item in items1.into_iter().chain(items2) {
        let key = svz_key(&item, &mut unique);
        if seen.insert(key) {
            deduped.push(item);
        }
    }
    let filtered: Vec<Value> = deduped
        .into_iter()
        .filter(|url| {
            let text = js_to_string(url);
            match url_parse(&text) {
                Ok(u) => url_origin(&u) == "https://chatgpt.com" && is_chatgpt_asset_path(&u.path),
                Err(_) => false,
            }
        })
        .collect();
    Ok(Value::Array(filtered))
}

/// Port of `extractChatGptWebFirstPartyAssetReferences`
/// (`open-sse/executors/chatgpt-web/firstParty.js:164`).
pub fn extract_chat_gpt_web_first_party_asset_references(
    source: Value,
    parent_asset_url: Value,
) -> Result<Value, String> {
    // `pattern.exec(source)` coerces via ToString; `./${m}` is resolved
    // against `new URL(rel, parentAssetUrl)` inside a try/catch per match.
    let text = js_to_string(&source);
    let parent_text = js_to_string(&parent_asset_url);
    let parent = url_parse(&parent_text).ok();

    let bytes = text.as_bytes();
    let mut references: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c != b'"' && c != b'\'' {
            i += 1;
            continue;
        }
        // Opening quote, then "./", then run of [A-Za-z0-9_-], then ".js",
        // then any quote char.
        let rest = &text[i + 1..];
        if !rest.starts_with("./") {
            i += 1;
            continue;
        }
        let after = &rest[2..];
        let run_len = after
            .bytes()
            .take_while(|&ch| ch.is_ascii_alphanumeric() || matches!(ch, b'_' | b'-'))
            .count();
        if run_len == 0 {
            i += 1;
            continue;
        }
        let after_name = &after[run_len..];
        let Some(stripped) = after_name.strip_prefix(".js") else {
            i += 1;
            continue;
        };
        if !matches!(stripped.chars().next(), Some('"') | Some('\'')) {
            i += 1;
            continue;
        }
        let capture = format!("{}.js", &after[..run_len]);
        let rel = format!("./{capture}");
        if let Some(base) = &parent
            && let Ok(resolved) = url_resolve_dot(base, &rel)
        {
            let href = url_to_string(&resolved);
            // requireChatGptAssetUrl(url.toString()): re-parse, validate
            // origin + path; failures are caught -> continue.
            if let Ok(u) = url_parse(&href)
                && url_origin(&u) == "https://chatgpt.com"
                && is_chatgpt_asset_path(&u.path)
                && seen.insert(href.clone())
            {
                references.push(href);
            }
        }
        i += 1;
    }
    Ok(Value::Array(
        references.into_iter().map(Value::String).collect(),
    ))
}

/// Port of `describeBridgeLoadFailure`
/// (`open-sse/executors/chatgpt-web/firstParty.js:441`).
pub fn describe_bridge_load_failure(signals: Value) -> Result<Value, String> {
    let base = "ChatGPT Web first-party bridge module failed to load";
    // `signals.length === 0` — arrays/strings carry their own length; other
    // objects read the `length` property; nullish raise the V8 TypeError.
    let length_val = match js_typeof(&signals) {
        "undefined" => {
            return Err("TypeError: Cannot read properties of undefined (reading 'length')".into());
        }
        "object" if signals.is_null() => {
            return Err("TypeError: Cannot read properties of null (reading 'length')".into());
        }
        "string" => Some(Value::from(
            js_bridge::js::string_units(&signals)
                .map(|u| u.len())
                .unwrap_or(0),
        )),
        _ if matches!(signals, Value::Array(_)) => Some(Value::from(
            signals.as_array().map(|a| a.len()).unwrap_or(0),
        )),
        _ => prop(&signals, "length")?.cloned(),
    };
    let is_empty = matches!(
        &length_val,
        Some(v) if js_typeof(v) == "number" && js_bridge::js::as_number(v) == Some(0.0)
    );
    if is_empty {
        return Ok(Value::String(format!(
            "{base} (no CSP violation, failed request or page error was captured)"
        )));
    }
    // `signals.find(...)` — only real Arrays carry a callable `find` over the
    // wire (functions cannot cross); everything else raises the TypeError.
    if !matches!(signals, Value::Array(_)) {
        return Err("TypeError: signals.find is not a function".to_string());
    }
    let items = signals.as_array().cloned().unwrap_or_default();
    let mut first_csp: Option<usize> = None;
    let mut first_req: Option<usize> = None;
    for (idx, sig) in items.iter().enumerate() {
        let kind = prop(sig, "kind")?;
        if string_eq(kind, "csp") && first_csp.is_none() {
            first_csp = Some(idx);
        }
        if string_eq(kind, "requestfailed") && first_req.is_none() {
            first_req = Some(idx);
        }
    }
    let ranked_idx = first_csp.or(first_req).unwrap_or(0);
    let ranked = items
        .get(ranked_idx)
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let kind = prop_or_undefined(&ranked, "kind")?;
    let detail = prop_or_undefined(&ranked, "detail")?;
    Ok(Value::String(format!(
        "{base}: {}: {}",
        js_to_string(&kind),
        js_to_string(&detail)
    )))
}

/// Port of `directModel` (`open-sse/executors/chatgpt-web/firstParty.js:520`).
pub fn direct_model(selection: Value) -> Result<Value, String> {
    let kind = prop(&selection, "kind")?;
    let mut out = Map::new();
    if string_eq(kind, "free") {
        out.insert("model".into(), Value::String("auto".into()));
        out.insert(
            "reason".into(),
            prop_or_undefined(&selection, "thinkEnabled")?,
        );
        return Ok(Value::Object(out));
    }
    let model_label = prop(&selection, "modelLabel")?;
    let base = if string_eq(model_label, "GPT-5.6 Sol") {
        "gpt-5-6"
    } else {
        "gpt-5-5"
    };
    let effort = prop(&selection, "effortIndex")?;
    if js_strict_eq_4(effort) {
        out.insert("model".into(), Value::String(format!("{base}-pro")));
        out.insert("reason".into(), Value::Bool(false));
        return Ok(Value::Object(out));
    }
    out.insert("model".into(), Value::String(base.to_string()));
    out.insert("reason".into(), Value::Bool(js_gt(effort, 0.0)));
    Ok(Value::Object(out))
}
