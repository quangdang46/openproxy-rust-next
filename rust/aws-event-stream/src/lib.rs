//! AWS EventStream binary framing — CRC32 and single-frame encoding.
//!
//! Real-Rust port of the codec half of 9router
//! `open-sse/utils/awsEventStream.js` (`crc32` + `encodeEventFrame`),
//! migrated off the rust-anything JS-semantics scaffold.
//!
//! Frame layout:
//! `[totalLength u32][headersLength u32][preludeCrc u32][headers][payload][messageCrc u32]`
//!
//! `parseEventFrame` stays JS — it needs `instanceof Uint8Array`
//! identity that cannot cross the bridge (`js_only` in
//! `rust-anything.json`). The JS wrapper
//! (`js/9router/open-sse/utils/awsEventStream.js`) still delegates to
//! this crate's `napi-compat` bridge.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (123 cases) through the typed API.
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md):
//! - **`crc32` takes `&[u8]`.** JS iterates any iterable applying
//!   `ToInt32` per element (strings yield chars → `NaN` → 0, nested
//!   arrays join, Maps/Sets iterate). Only byte slices are
//!   representable; corpus cases with non-array/non-`$bytes` receivers
//!   or non-numeric elements are skipped.
//! - **`encode_event_frame` takes plain `serde_json::Value`.** JS
//!   `Object.entries`/`String()`/`JSON.stringify` semantics are
//!   reproduced for plain JSON (integer-like keys sort first, `String()`
//!   coercion, V8-exact number formatting via `js-bridge`). Wire-marker
//!   objects other than `{"$undefined":true}` — which the typed API
//!   honors as JS `undefined` — are treated as ordinary objects
//!   (`$num`/`$utf16`/`$bytes`/`$map`/`$set` cannot appear in a plain
//!   `Value`; the corpus contains none in argument position).
//! - **Header values are `String()`-coerced**, not restricted to
//!   strings — matching the JS original (type-7 string headers).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/utils/awsEventStream.js` keep working during
//! the JS→Rust transition. They are slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free at the library level. The
// `napi-compat` transition module (src/napi.rs + src/wire.rs) retains
// the scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use js_bridge::js::{is_undefined, number_to_string};
use serde_json::{Map, Value};
use std::sync::LazyLock;

static CRC32_TABLE: LazyLock<[u32; 256]> = LazyLock::new(|| {
    let mut t = [0u32; 256];
    for (i, slot) in t.iter_mut().enumerate() {
        let mut v = i as u32;
        for _ in 0..8 {
            v = (v >> 1) ^ if v & 1 != 0 { 0xedb8_8320 } else { 0 };
        }
        *slot = v;
    }
    t
});

fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc = CRC32_TABLE[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffff_ffff
}

/// CRC-32 (IEEE, reflected — the same polynomial Node's `zlib.crc32`
/// and the AWS EventStream prelude/message CRCs use) over raw bytes.
///
/// Port of `crc32` (`open-sse/utils/awsEventStream.js:23`) restricted
/// to the byte-slice domain — see the module docs for the JS
/// iterable/`ToInt32` divergence.
pub fn crc32(bytes: &[u8]) -> u32 {
    crc32_bytes(bytes)
}

/// The only error `encodeEventFrame` can raise: `Object.entries(null)`
/// → JS `TypeError: Cannot convert undefined or null to object`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// `headers` was `null` (or `undefined` reaching `Object.entries`,
    /// which the typed `Option` maps to the `{}` default instead).
    NullHeaders,
}

impl std::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NullHeaders => {
                f.write_str("Cannot convert undefined or null to object")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

/// `Object.entries(obj)` key order: canonical array-index keys
/// ascending, then remaining string keys in insertion order.
fn entries_ordered(map: &Map<String, Value>) -> Vec<(String, Value)> {
    let mut index_keys: Vec<(u64, String, Value)> = Vec::new();
    let mut rest: Vec<(String, Value)> = Vec::new();
    for (k, v) in map {
        // JS array index: canonical numeric string, 0 <= i < 2^32-1
        if !k.is_empty()
            && k.len() <= 10
            && k.chars().all(|c| c.is_ascii_digit())
            && (k == "0" || !k.starts_with('0'))
            && k.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
        {
            let n = k.parse::<u64>().unwrap_or(0);
            index_keys.push((n, k.clone(), v.clone()));
            continue;
        }
        rest.push((k.clone(), v.clone()));
    }
    index_keys.sort_by_key(|(n, _, _)| *n);
    index_keys
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(rest)
        .collect()
}

/// JS `String(v)` for plain JSON values (`{"$undefined":true}` →
/// `"undefined"`; other marker objects → `"[object Object]"` — the
/// documented divergence).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undefined(x) || x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if is_undefined(v) {
                "undefined".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `JSON.stringify` for a plain JSON value — V8-exact number
/// formatting via `js-bridge`; `{"$undefined":true}` members are
/// dropped (objects) or emitted as `null` (arrays), matching JS
/// `undefined` semantics.
fn js_json_stringify(v: &Value) -> String {
    let mut out = String::new();
    write_json(v, &mut out);
    out
}

fn write_json(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Number(n) => {
            // serde_json `Value` cannot hold NaN/±Infinity.
            out.push_str(&number_to_string(n.as_f64().unwrap_or(0.0)));
        }
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if is_undefined(item) {
                    out.push_str("null");
                } else {
                    write_json(item, out);
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            if is_undefined(v) {
                // JSON.stringify(undefined) → undefined; only reachable
                // for a top-level marker, which callers filter first.
                out.push_str("null");
                return;
            }
            out.push('{');
            let mut first = true;
            for (k, val) in entries_ordered(o) {
                if is_undefined(&val) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(&k).unwrap_or_default());
                out.push(':');
                write_json(&val, out);
            }
            out.push('}');
        }
    }
}

/// `encodeEventFrame(headers, payload)` → the frame bytes.
///
/// Port of `encodeEventFrame` (`open-sse/utils/awsEventStream.js:147`)
/// restricted to the JSON domain:
///
/// - `headers`: `None` or `{"$undefined":true}` models the JS `= {}`
///   default parameter (applies only to `undefined`); `Some(Value::Null)`
///   reproduces the `Object.entries(null)` TypeError as
///   [`EncodeError::NullHeaders`]. Objects go through `Object.entries`
///   ordering; strings index UTF-16 code units; arrays index elements;
///   numbers/booleans have no enumerable own properties → no headers.
/// - `payload`: `None`, `Some(Value::Null)` or `{"$undefined":true}` →
///   empty payload; anything else → `JSON.stringify` → UTF-8.
///
/// Header entries are written as `[nameLen u8][name utf8][type=7]
/// [valueLen u16 BE][value utf8]` with `String(value)` coercion.
pub fn encode_event_frame(
    headers: Option<&Value>,
    payload: Option<&Value>,
) -> Result<Vec<u8>, EncodeError> {
    let empty_headers = Value::Object(Map::new());
    let headers = match headers {
        // `headers = {}` default parameter: only `undefined` triggers it.
        None => &empty_headers,
        Some(v) if is_undefined(v) => &empty_headers,
        Some(v) => v,
    };
    if headers.is_null() {
        return Err(EncodeError::NullHeaders);
    }

    // Object.entries semantics per input kind.
    let entries: Vec<(String, Value)> = match headers {
        Value::Object(o) => entries_ordered(o),
        // Object.entries on a string indexes UTF-16 code UNITS.
        Value::String(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| {
                (
                    i.to_string(),
                    Value::String(String::from_utf16_lossy(&[u])),
                )
            })
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        // number/bool → no enumerable own props → []
        _ => Vec::new(),
    };

    // Build header chunks: [nameLen u8][name utf8][type=7][valueLen u16][value utf8]
    let mut header_bytes = Vec::new();
    for (name, value) in &entries {
        let name_bytes = name.as_bytes();
        let value_str = js_to_string(value);
        let value_bytes = value_str.as_bytes();
        header_bytes.push((name_bytes.len() & 0xff) as u8);
        header_bytes.extend_from_slice(name_bytes);
        header_bytes.push(7); // string type
        let vlen = (value_bytes.len() & 0xffff) as u16;
        header_bytes.extend_from_slice(&vlen.to_be_bytes());
        header_bytes.extend_from_slice(value_bytes);
    }
    let headers_length = header_bytes.len() as u32;

    // payload: default null; undefined/null → empty.
    let payload_bytes: Vec<u8> = match payload {
        None => Vec::new(),
        Some(v) if v.is_null() || is_undefined(v) => Vec::new(),
        Some(v) => js_json_stringify(v).into_bytes(),
    };

    let total_length = 16u32 + headers_length + payload_bytes.len() as u32;
    let mut frame = vec![0u8; total_length as usize];
    frame[0..4].copy_from_slice(&total_length.to_be_bytes());
    frame[4..8].copy_from_slice(&headers_length.to_be_bytes());
    let prelude_crc = crc32_bytes(&frame[0..8]);
    frame[8..12].copy_from_slice(&prelude_crc.to_be_bytes());
    let mut offset = 12usize;
    frame[offset..offset + header_bytes.len()].copy_from_slice(&header_bytes);
    offset += header_bytes.len();
    frame[offset..offset + payload_bytes.len()].copy_from_slice(&payload_bytes);
    let msg_crc = crc32_bytes(&frame[..total_length as usize - 4]);
    frame[total_length as usize - 4..].copy_from_slice(&msg_crc.to_be_bytes());

    Ok(frame)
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
pub(crate) mod wire;
