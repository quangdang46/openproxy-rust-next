//! The Rust port of `src/lib/oauth/providers/`.
//!
//! Ported: `extractJsonPath` (`_shared.js`), `buildAuthorizeUrl` and
//! `decryptCallback` (`xiaomi-mimo.js`). Every other export stays JS-side —
//! see `js_only` in `rust-anything.json` (provider registry is mutable module
//! state, the rest is fetch/crypto-IO/DB or returns closures). The stubs below
//! exist only so the crate binds; the JS wrapper keeps the originals.

#![forbid(unsafe_code)]

use serde_json::Value;

// ──────────────────────────────────────────────────────────────────────────
// Shared JS-value helpers (marker objects as produced by index.cjs `enc`).
// ──────────────────────────────────────────────────────────────────────────

const MARKER_KEYS: [&str; 10] = [
    "$undefined",
    "$utf16",
    "$num",
    "$bigint",
    "$date",
    "$bytes",
    "$buffer",
    "$map",
    "$set",
    "$object",
];

/// Single-key marker key of a JS value JSON cannot express; `None` for plain
/// objects and non-objects.
fn marker(v: &Value) -> Option<&str> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    let k = o.keys().next()?.as_str();
    MARKER_KEYS.contains(&k).then_some(k)
}

fn is_undef(v: &Value) -> bool {
    marker(v) == Some("$undefined")
}

/// `v == null` — loose equality: only null and undefined match.
fn is_nullish(v: &Value) -> bool {
    matches!(v, Value::Null) || is_undef(v)
}

/// UTF-16 code units of a JS string (`String` or `$utf16` marker).
fn units(v: &Value) -> Option<Vec<u16>> {
    js_bridge::js::string_units(v)
}

/// `typeof v === "string"`.
fn is_str(v: &Value) -> bool {
    matches!(v, Value::String(_)) || marker(v) == Some("$utf16")
}

/// `typeof v === "number"` — plain numbers and the `$num` marker.
fn is_num(v: &Value) -> bool {
    matches!(v, Value::Number(_)) || marker(v) == Some("$num")
}

/// `typeof v === "object"` for the values `extractJsonPath` can meet:
/// arrays, plain objects and the object-valued markers (`$date`, `$bytes`,
/// `$buffer`, `$map`, `$set`). Strings/numbers/bigints/undefined are not.
fn is_obj(v: &Value) -> bool {
    match v {
        Value::Array(_) => true,
        Value::Object(_) => !matches!(
            marker(v),
            Some("$undefined" | "$utf16" | "$num" | "$bigint")
        ),
        _ => false,
    }
}

// ── extractJsonPath ───────────────────────────────────────────────────────

/// Whitespace `String.prototype.trim` removes (JS WhiteSpace + LineTerminator,
/// incl. U+FEFF which Unicode `White_Space` excludes).
fn is_js_ws(u: u16) -> bool {
    matches!(
        u,
        0x0009..=0x000D
            | 0x0020
            | 0x00A0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFEFF
    )
}

/// `for (const x of v)` items. Strings yield code points (surrogate pairs
/// together, lone surrogates as single-unit strings — `$utf16` markers keep
/// them lossless); arrays yield elements; Map yields `[k, v]` pairs; Set and
/// typed arrays (Uint8Array/Buffer) yield their values/bytes. Anything else
/// throws `TypeError: <expr> is not iterable` where `<expr>` is the source
/// text of the iterated expression (`paths` / `path` here).
fn iter_items(v: &Value, expr: &str) -> Result<Vec<Value>, String> {
    let not_iterable = || format!("TypeError: {expr} is not iterable");
    if is_str(v) {
        // INFALLIBLE: callers pass string values; `units` covers both forms.
        let u = units(v).unwrap_or_default();
        let mut out = Vec::new();
        let mut i = 0;
        while i < u.len() {
            let cu = u[i];
            if (0xD800..0xDC00).contains(&cu)
                && i + 1 < u.len()
                && (0xDC00..0xE000).contains(&u[i + 1])
            {
                out.push(js_bridge::js::utf16_string(&u[i..i + 2]));
                i += 2;
            } else {
                out.push(js_bridge::js::utf16_string(&u[i..i + 1]));
                i += 1;
            }
        }
        return Ok(out);
    }
    match v {
        Value::Array(a) => Ok(a.clone()),
        Value::Object(_) => match marker(v) {
            Some("$map") => {
                // JS Map iterator yields [key, value] entry arrays; the
                // `$map` encoding already stores them as pairs.
                Ok(v["$map"].as_array().cloned().unwrap_or_default())
            }
            Some("$set") => Ok(v["$set"].as_array().cloned().unwrap_or_default()),
            Some(k @ ("$bytes" | "$buffer")) => Ok(v[k]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|n| n.as_u64())
                        .map(Value::from)
                        .collect()
                })
                .unwrap_or_default()),
            _ => Err(not_iterable()),
        },
        _ => Err(not_iterable()),
    }
}

/// `ToString` of a value used as an array-join element or object key —
/// best-effort for the exotic markers; plain JSON is exact.
fn to_string_units(v: &Value) -> Vec<u16> {
    match v {
        Value::Null => Vec::new(), // join renders null/undefined as ""
        Value::Bool(b) => if *b {
            b"true".to_vec()
        } else {
            b"false".to_vec()
        }
        .into_iter()
        .map(u16::from)
        .collect(),
        Value::Number(_) => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(0.0))
            .encode_utf16()
            .collect(),
        Value::String(_) => units(v).unwrap_or_default(),
        Value::Array(a) => {
            // Array.prototype.join: elements ToString'd, null/undefined → "".
            let mut out = Vec::new();
            for (i, el) in a.iter().enumerate() {
                if i > 0 {
                    out.push(b',' as u16);
                }
                if !is_nullish(el) {
                    out.extend(to_string_units(el));
                }
            }
            out
        }
        Value::Object(_) => match marker(v) {
            Some("$utf16") => units(v).unwrap_or_default(),
            Some("$num") => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(0.0))
                .encode_utf16()
                .collect(),
            Some("$bigint") => v["$bigint"].as_str().unwrap_or("").encode_utf16().collect(),
            Some("$map") => b"[object Map]".iter().map(|&b| b as u16).collect(),
            Some("$set") => b"[object Set]".iter().map(|&b| b as u16).collect(),
            Some("$date") => {
                // UNKNOWN: Date.prototype.toString is locale/timezone dependent;
                // unreachable for realistic inputs (a Date used as a key).
                b"[object Date]".iter().map(|&b| b as u16).collect()
            }
            Some("$bytes") => {
                // Uint8Array.prototype.toString → Array join of the bytes.
                let mut out = Vec::new();
                let bytes = v["$bytes"].as_array().cloned().unwrap_or_default();
                for (i, b) in bytes.iter().enumerate() {
                    if i > 0 {
                        out.push(b',' as u16);
                    }
                    if let Some(n) = b.as_u64() {
                        out.extend(n.to_string().encode_utf16());
                    }
                }
                out
            }
            Some("$buffer") => {
                // Buffer.prototype.toString() → UTF-8 decode (lossy).
                let bytes: Vec<u8> = v["$buffer"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|n| n.as_u64().and_then(|n| u8::try_from(n).ok()))
                            .collect()
                    })
                    .unwrap_or_default();
                String::from_utf8_lossy(&bytes).encode_utf16().collect()
            }
            _ => b"[object Object]".iter().map(|&b| b as u16).collect(),
        },
    }
}

/// `ToPropertyKey(v)` — the UTF-16 units of the property name `v[key]` uses.
fn prop_key(v: &Value) -> Vec<u16> {
    match v {
        Value::Null => b"null".iter().map(|&b| b as u16).collect(),
        Value::Bool(b) => if *b {
            b"true".to_vec()
        } else {
            b"false".to_vec()
        }
        .into_iter()
        .map(u16::from)
        .collect(),
        _ if is_undef(v) => b"undefined".iter().map(|&b| b as u16).collect(),
        _ if is_num(v) => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(0.0))
            .encode_utf16()
            .collect(),
        _ if is_str(v) => units(v).unwrap_or_default(),
        _ if matches!(v, Value::Object(_)) && marker(v) == Some("$bigint") => {
            v["$bigint"].as_str().unwrap_or("").encode_utf16().collect()
        }
        _ => to_string_units(v),
    }
}

/// Canonical array-index check: `"0"`, `"1"`, … < 2³²−1 with no leading zeros.
fn array_index(key: Option<&str>) -> Option<usize> {
    let s = key?;
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return None;
    }
    let n: u64 = s.parse().ok()?;
    (n < 4_294_967_295).then_some(n as usize)
}

/// `cur[key]` where `cur` is object-typed. Prototype members are functions or
/// accessors whose results are never string/number here, so own-property
/// lookup is observationally exact — except `length`/`size`/typed-array
/// indices which ARE observable.
fn prop_get(cur: &Value, key: &[u16]) -> Value {
    let undef = js_bridge::js::undefined();
    // Object keys are valid UTF-8; a lone-surrogate key can never match.
    let key_str = String::from_utf16(key).ok();
    let key_ref = key_str.as_deref();
    match cur {
        Value::Array(items) => {
            if key_ref == Some("length") {
                return Value::from(items.len() as u64);
            }
            match array_index(key_ref).and_then(|i| items.get(i)) {
                Some(v) => v.clone(),
                None => undef,
            }
        }
        Value::Object(o) => match marker(cur) {
            Some(m @ ("$map" | "$set")) => {
                // Map/Set expose `size` (prototype accessor → number).
                if key_ref == Some("size") {
                    let n = o.get(m).and_then(Value::as_array).map_or(0, |a| a.len());
                    Value::from(n as u64)
                } else {
                    undef
                }
            }
            Some(m @ ("$bytes" | "$buffer")) => {
                // TypedArray/Buffer: canonical indices + `length`.
                let bytes = o
                    .get(m)
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if key_ref == Some("length") {
                    return Value::from(bytes.len() as u64);
                }
                match array_index(key_ref).and_then(|i| bytes.get(i)) {
                    Some(v) => v.clone(),
                    None => undef,
                }
            }
            Some("$date") => undef, // Date instances carry no own data props.
            _ => match key_str {
                Some(k) => o.get(&k).cloned().unwrap_or_else(js_bridge::js::undefined),
                None => undef,
            },
        },
        _ => undef,
    }
}

/// Port of `extractJsonPath` (`src/lib/oauth/providers/_shared.js:3`).
pub fn extract_json_path(root: Value, paths: Value) -> Result<Value, String> {
    let path_items = iter_items(&paths, "paths")?;
    for path in &path_items {
        let keys = iter_items(path, "path")?;
        let mut cur = root.clone();
        for key in &keys {
            if is_nullish(&cur) || !is_obj(&cur) {
                cur = js_bridge::js::undefined();
                break;
            }
            cur = prop_get(&cur, &prop_key(key));
        }
        if is_str(&cur) {
            // INFALLIBLE: `is_str` guarantees `units` succeeds.
            let u = units(&cur).unwrap_or_default();
            let start = u.iter().position(|&c| !is_js_ws(c));
            let end = u.iter().rposition(|&c| !is_js_ws(c));
            if let (Some(s), Some(e)) = (start, end)
                && s <= e
            {
                return Ok(js_bridge::js::utf16_string(&u[s..=e]));
            }
            // All-whitespace string: `cur.trim()` is "" → falsy → no return.
        } else if is_num(&cur) {
            // INFALLIBLE: `is_num` guarantees `as_number` succeeds.
            let f = js_bridge::js::as_number(&cur).unwrap_or(0.0);
            return Ok(Value::String(js_bridge::js::number_to_string(f)));
        }
    }
    Ok(Value::Null)
}

// ── buildAuthorizeUrl ─────────────────────────────────────────────────────

/// application/x-www-form-urlencoded percent-encode set used by
/// `URLSearchParams.toString()`: ASCII alphanumerics and `* - . _` pass
/// through, space becomes `+`, everything else is `%XX` of the UTF-8 bytes.
fn url_encode(s: &str, out: &mut String) {
    for &b in s.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'*' | b'-' | b'.' | b'_');
        if unreserved {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
}

/// Port of `buildAuthorizeUrl` (`src/lib/oauth/providers/xiaomi-mimo.js:100`).
/// `XIAOMI_MIMO_CONFIG.platformUrl` is `process.env.MIMO_PLATFORM_URL ||
/// "https://platform.xiaomimimo.com"` (constants/oauth.js:148) — the env read
/// happens at module load; `std::env` reads the same block `process.env`
/// wraps. Empty string is falsy in JS, so it falls back too.
pub fn build_authorize_url(
    public_key: String,
    redirect_uri: String,
    key_name: Option<String>,
) -> Result<String, String> {
    let platform_url = std::env::var("MIMO_PLATFORM_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://platform.xiaomimimo.com".to_string());
    let mut params = String::new();
    for (i, (k, v)) in [
        ("pk", public_key.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("kn", "mimocode"),
    ]
    .into_iter()
    .enumerate()
    {
        if i > 0 {
            params.push('&');
        }
        url_encode(k, &mut params);
        params.push('=');
        url_encode(v, &mut params);
    }
    // `if (keyName)` — empty string is falsy and is not appended.
    if let Some(kn) = key_name
        && !kn.is_empty()
    {
        params.push_str("&key_name=");
        url_encode(&kn, &mut params);
    }
    Ok(format!("{platform_url}/authorize?{params}"))
}

// ── decryptCallback ───────────────────────────────────────────────────────

/// Port of `decryptCallback` (`src/lib/oauth/providers/xiaomi-mimo.js:43`).
pub fn decrypt_callback(
    private_key_der: serde_json::Value,
    encrypted_b64: String,
) -> Result<serde_json::Value, String> {
    decrypt_callback_inner(&private_key_der, &encrypted_b64)
}

fn decrypt_callback_inner(
    private_key_der: &serde_json::Value,
    encrypted_b64: &str,
) -> Result<serde_json::Value, String> {
    // `Buffer.from(encryptedB64, "base64")` — Node's base64 decoder ignores
    // characters outside the alphabet and tolerates missing padding.
    let raw = b64_decode(encrypted_b64);
    if raw.len() < 12 + 32 + 16 + 1 {
        return Err(format!(
            "Error: Encrypted payload too short: {} bytes",
            raw.len()
        ));
    }
    let nonce = &raw[0..12];
    let ephemeral_pub_raw = &raw[12..44];
    let tag_start = raw.len() - 16;
    let ciphertext = &raw[44..tag_start];
    let tag = &raw[tag_start..];

    // PKCS8 DER for X25519 generated by node:crypto is the fixed 48-byte
    // `302e…04220420` prefix + 32-byte seed; the seed is the last 32 bytes.
    // `privateKeyDer` is a Buffer in real callers → `$buffer` marker; a
    // Uint8Array also works for createPrivateKey → `$bytes`.
    let der: Vec<u8> = match marker(private_key_der) {
        Some(k @ ("$buffer" | "$bytes")) => private_key_der[k]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_u64().and_then(|n| u8::try_from(n).ok()))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    const PKCS8_PREFIX: [u8; 16] = [
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x6e, 0x04, 0x22, 0x04,
        0x20,
    ];
    if der.len() != 48 || !der.starts_with(&PKCS8_PREFIX) {
        return Err("Error: error:1E08010C:DECODER routines::unsupported".to_string());
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&der[16..48]);

    // ECDH: X25519(clientPrivate, ephemeralPublic) → SHA256(sharedSecret).
    let secret = x25519_dalek::StaticSecret::from(seed);
    let public = x25519_dalek::PublicKey::from(
        <[u8; 32]>::try_from(ephemeral_pub_raw)
            .map_err(|_| "Error: error:1E08010C:DECODER routines::unsupported".to_string())?,
    );
    let shared = secret.diffie_hellman(&public);
    use sha2::Digest as _;
    let derived: [u8; 32] = sha2::Sha256::digest(shared.to_bytes()).into();

    // AES-256-GCM decrypt over ciphertext‖tag.
    use aes_gcm::aead::{Aead as _, KeyInit as _};
    let cipher = aes_gcm::Aes256Gcm::new_from_slice(&derived)
        .map_err(|_| "Error: error:1E08010C:DECODER routines::unsupported".to_string())?;
    let mut ct_tag = ciphertext.to_vec();
    ct_tag.extend_from_slice(tag);
    let plaintext = cipher
        .decrypt(
            aes_gcm::Nonce::from_slice(nonce),
            aes_gcm::aead::Payload {
                msg: &ct_tag,
                aad: &[],
            },
        )
        .map_err(|_| "Error: Unsupported state or unable to authenticate data".to_string())?;

    let text = String::from_utf8(plaintext)
        .map_err(|_| "Error: error:1E08010C:DECODER routines::unsupported".to_string())?;
    let parsed: Value = serde_json::from_str(&text)
        .map_err(|_| "SyntaxError: Unexpected token in JSON".to_string())?;

    // `!parsed || typeof parsed !== "object"` — arrays pass (typeof "object"
    // and truthy); every scalar JSON value throws.
    if !matches!(parsed, Value::Object(_) | Value::Array(_)) {
        return Err("Error: Decrypted payload is not a valid object".to_string());
    }
    // `parsed.x || fallback`: falsy (null/undefined/false/0/""/NaN) → fallback,
    // otherwise the raw value crosses through unchanged (any type).
    let pick = |k: &str, fallback: Value| -> Value {
        let v = match &parsed {
            Value::Object(o) => o.get(k),
            _ => None, // arrays have no own `uid`/`sk`/`url` props here
        };
        match v {
            Some(x) if js_truthy(x) => x.clone(),
            _ => fallback,
        }
    };
    Ok(serde_json::json!({
        "uid": pick("uid", Value::Null),
        "sk": pick("sk", Value::Null),
        "url": pick("url", Value::String("https://api.xiaomimimo.com/v1".to_string())),
    }))
}

/// JS truthiness for the `parsed.x || fallback` checks.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Node `Buffer.from(s, "base64")`: ignores non-alphabet chars, tolerates
/// missing padding, stops at the first invalid quantum.
fn b64_decode(s: &str) -> Vec<u8> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = s
        .bytes()
        .filter(|&b| val(b).is_some() || b == b'=')
        .collect();
    // Truncate at the first '=' padding, then decode complete quanta.
    let end = clean.iter().position(|&b| b == b'=').unwrap_or(clean.len());
    let clean = &clean[..end];
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut nbits = 0u32;
    for &b in clean {
        acc = (acc << 6) | val(b).unwrap_or(0) as u32;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    out
}

// ── js_only stubs ─────────────────────────────────────────────────────────

/// Port of `getProvider` (`src/lib/oauth/providers/index.js:76`) — js_only.
pub fn get_provider(_name: serde_json::Value) -> Result<serde_json::Value, String> {
    Err("js_only: getProvider needs the JS PROVIDERS registry (mutable module state)".into())
}

/// Port of `getProviderNames` (`src/lib/oauth/providers/index.js:89`) — js_only.
pub fn get_provider_names() -> Result<serde_json::Value, String> {
    Err("js_only: getProviderNames needs the JS PROVIDERS registry".into())
}

/// Port of `generateAuthData` (`src/lib/oauth/providers/index.js:97`) — js_only.
pub async fn generate_auth_data(
    _provider_name: serde_json::Value,
    _redirect_uri: serde_json::Value,
    _meta: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: generateAuthData uses generatePKCE + the JS provider registry".into())
}

/// Port of `exchangeTokens` (`src/lib/oauth/providers/index.js:139`) — js_only.
pub async fn exchange_tokens(
    _provider_name: serde_json::Value,
    _code: serde_json::Value,
    _redirect_uri: serde_json::Value,
    _code_verifier: serde_json::Value,
    _state: serde_json::Value,
    _meta: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: exchangeTokens performs fetch() to provider token endpoints".into())
}

/// Port of `requestDeviceCode` (`src/lib/oauth/providers/index.js:158`) — js_only.
pub async fn request_device_code(
    _provider_name: serde_json::Value,
    _code_challenge: serde_json::Value,
    _options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Err("js_only: requestDeviceCode performs fetch() to device-code endpoints".into())
}

/// Port of `pollForToken` (`src/lib/oauth/providers/index.js:173`) — js_only.
pub async fn poll_for_token(
    _provider_name: serde_json::Value,
    _device_code: serde_json::Value,
    _code_verifier: serde_json::Value,
    _extra_data: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Err("js_only: pollForToken performs fetch() polling".into())
}

/// Port of `backfillCodexEmails` (`src/lib/oauth/providers/index.js:232`) — js_only.
pub async fn backfill_codex_emails(_stdout: &mut String) -> Result<serde_json::Value, String> {
    Err("js_only: backfillCodexEmails does SQLite IO via @/lib/localDb".into())
}

/// Port of `createMinimaxCodeProvider` (`minimax-code-shared.js:64`) — js_only.
pub fn create_minimax_code_provider(_site: serde_json::Value) -> Result<serde_json::Value, String> {
    Err("js_only: returns a provider object with fetch()-backed methods".into())
}

/// Port of `createQoderProvider` (`qoder.js:9`) — js_only.
pub fn create_qoder_provider(_config: serde_json::Value) -> Result<serde_json::Value, String> {
    Err("js_only: returns a provider object with network-backed methods".into())
}

/// Port of `generateKeyPair` (`xiaomi-mimo.js:15`) — js_only.
pub fn generate_key_pair() -> Result<serde_json::Value, String> {
    Err("js_only: crypto.generateKeyPairSync is CSPRNG".into())
}

/// Port of `getKeyName` (`xiaomi-mimo.js:114`) — js_only.
pub fn get_key_name() -> Result<serde_json::Value, String> {
    Err("js_only: reads process.env".into())
}
