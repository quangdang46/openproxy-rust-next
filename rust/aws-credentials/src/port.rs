//! The Rust port of `open-sse/shared/awsCredentials.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// ============================ JS value helpers ==============================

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
            } else if is_undef(v) {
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

/// `obj.key` on plain objects only; primitives/arrays read as `undefined`
/// (property access boxes them and finds nothing this module touches).
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) if !is_undef(v) => o.get(key),
        _ => None,
    }
}

/// `v.key` reproducing the V8 property-access TypeError on nullish receivers.
fn js_prop_read<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if is_nullish(v) {
        let kind = if v.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {kind} (reading '{key}')"
        ));
    }
    Ok(safe_prop(v, key))
}

/// `a?.b` — optional chain: nullish short-circuits to `undefined`, never throws.
fn js_opt_chain<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if is_nullish(v) {
        None
    } else {
        safe_prop(v, key)
    }
}

// ------------------------------ strings (UTF-16) ----------------------------

const JS_WS: &[u16] = &[
    0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004,
    0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
];

fn is_js_space(u: u16) -> bool {
    JS_WS.contains(&u)
}

/// `String.prototype.trim` over UTF-16 units.
fn js_trim(u: &[u16]) -> Vec<u16> {
    let mut s = 0;
    let mut e = u.len();
    while s < e && is_js_space(u[s]) {
        s += 1;
    }
    while e > s && is_js_space(u[e - 1]) {
        e -= 1;
    }
    u[s..e].to_vec()
}

fn units(v: &[u16]) -> Value {
    js_bridge::js::utf16_string(v)
}

// --------------------------- JSON.stringify (error path) --------------------

/// `JSON.stringify(v)` for the values that can appear as `rawRegion`.
/// Marker objects stand in for the JS values they encode; a BigInt throws
/// the same TypeError V8 raises inside `JSON.stringify`.
fn js_json_stringify(v: &Value) -> Result<String, String> {
    let mut out = String::new();
    js_json_write(v, &mut out, 0)?;
    Ok(out)
}

fn js_json_write(v: &Value, out: &mut String, depth: usize) -> Result<(), String> {
    if depth > 10_000 {
        return Err("TypeError: Converting circular structure to JSON".into());
    }
    // Marker objects first: they name a JS value, not a plain object.
    if is_undef(v) {
        return Err("__undefined__".into()); // sentinel: JSON.stringify → undefined
    }
    if marker(v, "$bigint").is_some() {
        return Err("TypeError: Do not know how to serialize a BigInt".into());
    }
    if let Some(n) = js_bridge::js::as_number(v) {
        // $num marker or plain number.
        if n.is_nan() || n.is_infinite() {
            out.push_str("null");
        } else {
            out.push_str(&js_bridge::js::number_to_string(n));
        }
        return Ok(());
    }
    if let Some(d) = marker(v, "$date").and_then(|d| d.as_str()) {
        // Date#toJSON → ISO string, or null for an invalid date.
        if d == "Invalid" {
            out.push_str("null");
        } else {
            js_json_quote_str(d, out);
        }
        return Ok(());
    }
    if let Some(b) = marker(v, "$bytes") {
        // Uint8Array → {"0":b,...}
        out.push('{');
        if let Some(arr) = b.as_array() {
            for (i, x) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('"');
                out.push_str(&i.to_string());
                out.push_str("\":");
                js_json_write(x, out, depth + 1)?;
            }
        }
        out.push('}');
        return Ok(());
    }
    if let Some(b) = marker(v, "$buffer") {
        // Buffer → {"type":"Buffer","data":[...]}
        out.push_str("{\"type\":\"Buffer\",\"data\":");
        js_json_write(b, out, depth + 1)?;
        out.push('}');
        return Ok(());
    }
    if marker(v, "$map").is_some() || marker(v, "$set").is_some() {
        // Map/Set have no enumerable own properties → "{}".
        out.push_str("{}");
        return Ok(());
    }
    // Strings (plain or $utf16-marked) — JSON.stringify escapes lone
    // surrogates as \uXXXX.
    if let Some(u) = js_bridge::js::string_units(v) {
        js_json_quote_units(&u, out);
        return Ok(());
    }
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_nan() || f.is_infinite() {
                out.push_str("null");
            } else {
                out.push_str(&js_bridge::js::number_to_string(f));
            }
        }
        Value::String(s) => js_json_quote_str(s, out),
        Value::Array(arr) => {
            out.push('[');
            for (i, x) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                match js_json_write(x, out, depth + 1) {
                    Ok(()) => {}
                    Err(e) if e == "__undefined__" => out.push_str("null"),
                    Err(e) => return Err(e),
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            let mut first = true;
            for (k, x) in o {
                // Undefined-valued properties are dropped like JSON.stringify;
                // a BigInt value throws via js_json_write below.
                let mut tmp = String::new();
                match js_json_write(x, &mut tmp, depth + 1) {
                    Ok(()) => {}
                    Err(e) if e == "__undefined__" => continue,
                    Err(e) => return Err(e),
                }
                if !first {
                    out.push(',');
                }
                first = false;
                js_json_quote_str(k, out);
                out.push(':');
                out.push_str(&tmp);
            }
            out.push('}');
        }
    }
    Ok(())
}

/// JSON string quoting over UTF-16 units: lone surrogates escape as \uXXXX,
/// surrogate pairs decode to the scalar, control chars use short escapes.
fn js_json_quote_units(u: &[u16], out: &mut String) {
    out.push('"');
    let mut i = 0;
    while i < u.len() {
        let c = u[i];
        i += 1;
        match c {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x0a => out.push_str("\\n"),
            0x0d => out.push_str("\\r"),
            0x09 => out.push_str("\\t"),
            0x08 => out.push_str("\\b"),
            0x0c => out.push_str("\\f"),
            0xd800..=0xdbff if i < u.len() && (0xdc00..=0xdfff).contains(&u[i]) => {
                let cp = 0x10000 + (((c as u32) - 0xd800) << 10) + ((u[i] as u32) - 0xdc00);
                i += 1;
                if let Some(ch) = char::from_u32(cp) {
                    out.push(ch);
                }
            }
            0xd800..=0xdfff => out.push_str(&format!("\\u{:04x}", c)),
            c if c < 0x20 => out.push_str(&format!("\\u{:04x}", c)),
            c => {
                if let Ok(s) = String::from_utf16(&[c]) {
                    out.push_str(&s);
                }
            }
        }
    }
    out.push('"');
}

fn js_json_quote_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ------------------------------ detectCredentialMode ------------------------

/// `detectCredentialMode(credentials)`.
pub fn detect_credential_mode(credentials: Value) -> Result<Value, String> {
    // `credentials?.providerSpecificData || {}` — optional chain, then `||`.
    let psd = js_opt_chain(&credentials, "providerSpecificData")
        .cloned()
        .unwrap_or_else(|| Value::Null);
    let psd = if js_truthy(&psd) {
        psd
    } else {
        Value::Object(Map::new())
    };
    // `psd.profile` truthy → "profile", else "static".
    let profile = safe_prop(&psd, "profile");
    let mode = if profile.is_some_and(js_truthy) {
        "profile"
    } else {
        "static"
    };
    Ok(Value::String(mode.into()))
}

// ------------------------------ resolveRegion --------------------------------

const REGION_ERR_TAIL: &str = " A region looks like \"us-east-1\": lowercase letters, digits and hyphens only. It is used to build the Bedrock hostname, so anything else is rejected rather than sent to an unintended host.";

/// `resolveRegion(credentials, env = process.env)`.
pub fn resolve_region(credentials: Value, env: Value) -> Result<Value, String> {
    // candidates are evaluated left-to-right: `credentials?.providerSpecificData?.region`
    // first (safe-chained, cannot throw), then the two `env.X` reads — which are NOT
    // optional-chained, so a nullish env throws during construction, before `.find`.
    let psd = js_opt_chain(&credentials, "providerSpecificData")
        .cloned()
        .unwrap_or(Value::Null);
    let psd_region = js_opt_chain(&psd, "region").cloned();

    // `env = process.env` default: an undefined env arg means the real process
    // environment — `std::env` reads the same block `process.env` wraps
    // (including runtime setenv/SetEnvironmentVariable mutations). `null` is
    // NOT defaulted — `env.AWS_REGION` throws on it below.
    let (aws_region, aws_default) = if is_undef(&env) {
        (
            std::env::var("AWS_REGION").ok().map(Value::String),
            std::env::var("AWS_DEFAULT_REGION").ok().map(Value::String),
        )
    } else {
        (
            js_prop_read(&env, "AWS_REGION")?.cloned(),
            js_prop_read(&env, "AWS_DEFAULT_REGION")?.cloned(),
        )
    };

    let candidates: [(&str, Option<Value>); 4] = [
        ("providerSpecificData.region", psd_region),
        ("the AWS_REGION environment variable", aws_region),
        ("the AWS_DEFAULT_REGION environment variable", aws_default),
        (
            "the built-in default",
            Some(Value::String("us-east-1".into())),
        ),
    ];
    // `candidates.find(([value]) => value)` — first TRUTHY raw value; the
    // built-in default is always truthy so a match is guaranteed.
    let mut found: Option<(Value, &str)> = None;
    for (source, v) in &candidates {
        match v {
            Some(v) if js_truthy(v) => {
                found = Some((v.clone(), *source));
                break;
            }
            _ => {}
        }
    }
    let (raw_region, source) = found.unwrap_or((Value::Null, ""));

    // `typeof rawRegion === "string" ? rawRegion.trim() : rawRegion`
    let trimmed = if js_typeof(&raw_region) == "string" {
        let u = js_bridge::js::string_units(&raw_region).unwrap_or_default();
        units(&js_trim(&u))
    } else {
        raw_region.clone()
    };

    // `/^[a-z0-9][a-z0-9-]{0,30}$/` on the trimmed string (1–31 units).
    let is_lower_alnum = |c: u16| (0x61..=0x7a).contains(&c) || (0x30..=0x39).contains(&c);
    let is_region_char = |c: u16| is_lower_alnum(c) || c == b'-' as u16;
    let valid = js_typeof(&trimmed) == "string" && {
        let u = js_bridge::js::string_units(&trimmed).unwrap_or_default();
        (1..=31).contains(&u.len())
            && is_lower_alnum(u[0])
            && u[1..].iter().all(|&c| is_region_char(c))
    };

    if !valid {
        // `Invalid AWS region ${JSON.stringify(rawRegion)} from ${source}. …`
        // JSON.stringify may itself throw (BigInt) — that error propagates.
        let json = match js_json_stringify(&raw_region) {
            Ok(s) => s,
            Err(e) if e == "__undefined__" => "undefined".to_string(),
            Err(e) => return Err(e),
        };
        return Err(format!(
            "Invalid AWS region {json} from {source}.{REGION_ERR_TAIL}"
        ));
    }
    Ok(trimmed)
}
