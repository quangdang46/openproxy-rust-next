//! AWS credential helpers — real-Rust port of the sync exports of
//! 9router `open-sse/shared/awsCredentials.js`, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! adapter at `js/9router/open-sse/shared/awsCredentials.js` (the
//! async `resolveAwsCredentials` SDK/cache path and
//! `clearAwsCredentialCache` stay JS-side and are not part of this
//! crate).
//!
//! Semantics, mirroring the recorded JS original:
//! - [`detect_credential_mode`] — `credentials?.providerSpecificData
//!   || {}` truthy → reads `.profile`; truthy →
//!   [`CredentialMode::Profile`], else [`CredentialMode::Static`].
//! - [`resolve_region`] — first *truthy* candidate wins, in order:
//!   `credentials.providerSpecificData.region`, `AWS_REGION`,
//!   `AWS_DEFAULT_REGION`, then the built-in `"us-east-1"`. Strings
//!   are JS-`trim`med (full JS whitespace set over UTF-16 units) and
//!   must match `^[a-z0-9][a-z0-9-]{0,30}$` (1–31 UTF-16 units);
//!   anything else raises `Invalid AWS region <JSON.stringify(raw)>
//!   from <source>. <tail>`.
//!
//! `env` is `Option<&Value>`: `None` reads the process environment
//! (`std::env`, the same block `process.env` wraps); `Some` reads the
//! two keys off a plain object (JS `env.AWS_REGION` is *not*
//! optional-chained — a `null` env throws a TypeError, unrepresentable
//! in the typed domain and documented below).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (940 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`, `{"$bigint":…}`, `{"$aliasproto":…}`)
//!   are a rust-anything transport artifact; the typed API treats them
//!   as ordinary objects. Recorded cases containing markers are
//!   skipped and counted.
//! - **`env: null`** throws `TypeError: Cannot read properties of
//!   null` in JS; `Option` cannot express `null` — such recorded cases
//!   are skipped.
//! - **`undefined` members** model as absent keys / `None`.
//! - **Error-message `JSON.stringify`** is reproduced for the plain
//!   JSON domain (JS number formatting via `js-bridge`, JS string
//!   escaping); `BigInt` raw regions (marker-only) are unrepresentable.
//! - **Non-UTF8 process env vars** read as `None` (JS would surface
//!   them as strings); not reachable from recorded cases.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/awsCredentials.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::Value;

// ---- JS-semantics helpers (plain JSON only) --------------------------------

/// JS truthiness for plain JSON values.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj?.key` — nullish short-circuits; primitives yield `None`
/// (boxed property reads find nothing this module touches).
fn opt_chain<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if v.is_null() {
        return None;
    }
    prop(v, key)
}

/// `obj.key` on plain objects only.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

// ---- JS trim (UTF-16 whitespace set) ----------------------------------------

/// `String.prototype.trim`'s whitespace set as `char`s (all BMP).
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{0020}'
            | '\u{0009}'
            | '\u{000a}'
            | '\u{000d}'
            | '\u{000b}'
            | '\u{000c}'
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn js_trim_str(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

// ---- JSON.stringify for the plain-JSON domain -------------------------------

/// `JSON.stringify(v)` for plain JSON values, reproducing V8 output:
/// JS number formatting (`1e+21`, `-0` → `0`), JS string escaping.
fn js_json_stringify(v: &Value) -> String {
    let mut out = String::new();
    js_json_write(v, &mut out);
    out
}

fn js_json_write(v: &Value, out: &mut String) {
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
                js_json_write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            let mut first = true;
            for (k, x) in o {
                if !first {
                    out.push(',');
                }
                first = false;
                js_json_quote_str(k, out);
                out.push(':');
                js_json_write(x, out);
            }
            out.push('}');
        }
    }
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

// ---- public API ---------------------------------------------------------------

/// `detectCredentialMode`'s return value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialMode {
    /// `providerSpecificData.profile` is truthy.
    Profile,
    /// Otherwise.
    Static,
}

impl CredentialMode {
    /// The JS string result (`"profile"` / `"static"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            CredentialMode::Profile => "profile",
            CredentialMode::Static => "static",
        }
    }
}

/// `detectCredentialMode(credentials)`.
pub fn detect_credential_mode(credentials: &Value) -> CredentialMode {
    // `credentials?.providerSpecificData || {}`
    let psd_raw = opt_chain(credentials, "providerSpecificData");
    let psd = match psd_raw {
        Some(v) if js_truthy(v) => v,
        _ => return CredentialMode::Static, // {} has no truthy profile
    };
    // `psd.profile` truthy → "profile".
    match prop(psd, "profile") {
        Some(p) if js_truthy(p) => CredentialMode::Profile,
        _ => CredentialMode::Static,
    }
}

const REGION_ERR_TAIL: &str = " A region looks like \"us-east-1\": lowercase letters, digits and hyphens only. It is used to build the Bedrock hostname, so anything else is rejected rather than sent to an unintended host.";

/// `resolveRegion(credentials, env = process.env)`.
///
/// `env`: `None` reads `AWS_REGION`/`AWS_DEFAULT_REGION` from the
/// process environment; `Some(&Value)` reads them off a plain object.
pub fn resolve_region(credentials: &Value, env: Option<&Value>) -> Result<String, String> {
    // `credentials?.providerSpecificData?.region` (safe-chained).
    let psd = opt_chain(credentials, "providerSpecificData");
    let psd_region = psd.and_then(|p| opt_chain(p, "region"));

    // `env.AWS_REGION` / `env.AWS_DEFAULT_REGION` — non-optional reads.
    let (aws_region, aws_default) = match env {
        None => (
            std::env::var("AWS_REGION").ok().map(Value::String),
            std::env::var("AWS_DEFAULT_REGION").ok().map(Value::String),
        ),
        Some(e) => (
            prop(e, "AWS_REGION").cloned(),
            prop(e, "AWS_DEFAULT_REGION").cloned(),
        ),
    };

    let candidates: [(&str, Option<Value>); 4] = [
        ("providerSpecificData.region", psd_region.cloned()),
        ("the AWS_REGION environment variable", aws_region),
        ("the AWS_DEFAULT_REGION environment variable", aws_default),
        (
            "the built-in default",
            Some(Value::String("us-east-1".into())),
        ),
    ];
    // First TRUTHY raw value; the built-in default is always truthy.
    let mut found: Option<(Value, &str)> = None;
    for (source, v) in &candidates {
        if let Some(v) = v
            && js_truthy(v)
        {
            found = Some((v.clone(), *source));
            break;
        }
    }
    let (raw_region, source) = found.unwrap_or((Value::Null, ""));

    // `typeof rawRegion === "string" ? rawRegion.trim() : rawRegion`
    let trimmed = match &raw_region {
        Value::String(s) => Value::String(js_trim_str(s).to_string()),
        other => other.clone(),
    };

    // `/^[a-z0-9][a-z0-9-]{0,30}$/` on the trimmed UTF-16 units.
    let valid = match &trimmed {
        Value::String(s) => {
            let units: Vec<u16> = s.encode_utf16().collect();
            let is_lower_alnum = |c: u16| (0x61..=0x7a).contains(&c) || (0x30..=0x39).contains(&c);
            let is_region_char = |c: u16| is_lower_alnum(c) || c == b'-' as u16;
            (1..=31).contains(&units.len())
                && is_lower_alnum(units[0])
                && units[1..].iter().all(|&c| is_region_char(c))
        }
        _ => false,
    };

    if !valid {
        return Err(format!(
            "Invalid AWS region {} from {source}.{REGION_ERR_TAIL}",
            js_json_stringify(&raw_region)
        ));
    }
    match trimmed {
        Value::String(s) => Ok(s),
        _ => unreachable!(),
    }
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
