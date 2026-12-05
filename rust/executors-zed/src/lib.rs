//! Zed executor pure helpers — real Rust port of 9router
//! `open-sse/executors/zed.js` (`normalizeZedProvider`, `unwrapZedLine`,
//! `normalizeStatus`), recorded from `rust/executors-zed-oracle-tmp/oracle.mjs`.
//!
//! The typed API works on plain JSON (`serde_json::Value`) at the input
//! boundary: the JS original accepts unknown values and coerces them with
//! `String(v || "")` / truthiness / `typeof` checks. Outputs are typed:
//! [`ZedProvider`], [`ZedLine`] and [`ZedStatus`], each with `to_value()`
//! reproducing the JS object shape and key order.
//!
//! Semantics (source: `js/9router/open-sse/executors/zed.js:46-146`,
//! `rust/executors-zed-oracle-tmp/oracle.mjs:17-59`):
//! - `normalizeZedProvider`: explicit provider spellings (`anthropic`,
//!   `openai`/`open_ai`, `google`/`gemini`, `xai`/`x_ai`/`x-ai`) win; else
//!   infer from the model name (`claude`/`gemini`/`grok`/`xai`), default
//!   `open_ai`. Both inputs are `String(v || "").toLowerCase()`.
//! - `unwrapZedLine`: `line.replace(/\r$/, "").trim()` (one trailing CR),
//!   optional `data:` prefix strip + leading-whitespace trim, `[DONE]` →
//!   `{done:true}`, JSON parse failure/empty line → `None`, parsed objects
//!   carrying own `event`/`status` yield that member alone, everything else
//!   is wrapped as `{event: parsed}`.
//! - `normalizeStatus`: falsy/non-object-non-string → `None`; string →
//!   `{type: s}`; object → first `Object.keys` key (integer-index keys
//!   first, ascending, then insertion order), and if its value has JS
//!   `typeof "object"` (including `null`) spread that value over
//!   `{type: key}` (later members override `type`, keeping its position).
//!   Otherwise the object is returned unchanged.
//!
//! Executor wiring (`buildProviderRequest`, `initProviderState`,
//! `convertProviderEvent`, `createErrorChunk`, `enqueueSseObject`,
//! `wrapZedCompletionStream`, `ZedExecutor`) stays in JS: it depends on
//! translators, streams, `Date.now()` and fetch (`js_only` in the oracle).
//!
//! Recorded-case verification: `tests/recorded.rs` replays all 112 cases
//! from the rust-anything `cases.jsonl`; `tests/unit.rs` covers the
//! provider aliases, NDJSON line shapes and status spreading that the
//! small corpus under-covers.
//!
//! Divergences (`INTENTIONAL_CHANGE` candidates — see
//! `docs/migration/real-crate-migration.md`):
//! - Wire-marker objects (`{"$undefined":…}`, `{"$utf16":…}`, …) are a
//!   rust-anything transport artifact; the typed API treats them as plain
//!   objects. No marker cases exist in this corpus.
//! - JS `String()` coercion of arbitrary objects (e.g. objects defining
//!   `toString`/`valueOf`, or BigInt/Symbol values) is unrepresentable in
//!   plain JSON; `String()` of plain JSON values is preserved.
//! - `line.replace` TypeErrors for null/undefined/non-string inputs are
//!   returned as [`UnwrapError`] instead of being thrown across N-API.
//!   The `napi-compat` bridge still surfaces them as errors.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the JS→Rust
//! transition. Scheduled for deletion with that feature.

// The real API is unsafe-free; the compat bridge retains the scaffold's
// unsafe wire-buffer access, so no crate-level `#![forbid(unsafe_code)]`.

use serde_json::{Map, Value, json};

/// The wire values accepted by Zed's `POST /completions` `provider` field
/// (`js/9router/open-sse/executors/zed.js:39-44`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZedProvider {
    Anthropic,
    OpenAi,
    Google,
    XAi,
}

impl ZedProvider {
    /// The exact string sent to `cloud.zed.dev`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "open_ai",
            Self::Google => "google",
            Self::XAi => "x_ai",
        }
    }

    /// JSON string result, matching the JS return value.
    pub fn to_value(self) -> Value {
        Value::String(self.as_str().to_string())
    }
}

/// One decoded NDJSON line from the Zed completion stream, or `None` for
/// a blank/unparseable line (`unwrapZedLine` returns JS `null`).
#[derive(Debug, Clone, PartialEq)]
pub enum ZedLine {
    Done,
    Event(Value),
    Status(Value),
}

impl ZedLine {
    /// The JS-shaped `{done:true}` / `{event:…}` / `{status:…}` object.
    pub fn to_value(&self) -> Value {
        let key = match self {
            Self::Done => return json!({ "done": true }),
            Self::Event(_) => "event",
            Self::Status(_) => "status",
        };
        let value = match self {
            Self::Event(v) | Self::Status(v) => v,
            Self::Done => unreachable!(),
        };
        let mut out = Map::new();
        out.insert(key.to_string(), value.clone());
        Value::Object(out)
    }
}

/// Error from `.replace` on a non-string `line`, with the V8 message
/// recorded in `cases.jsonl:89-100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnwrapError {
    Null,
    Undefined,
    NotAString,
}

impl UnwrapError {
    /// The bare `Error.message` from the JS original.
    pub fn message(self) -> &'static str {
        match self {
            Self::Null => "Cannot read properties of null (reading 'replace')",
            Self::Undefined => "Cannot read properties of undefined (reading 'replace')",
            Self::NotAString => "line.replace is not a function",
        }
    }
}

impl std::fmt::Display for UnwrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for UnwrapError {}

/// A normalized Zed NDJSON status frame.
#[derive(Debug, Clone, PartialEq)]
pub enum ZedStatus {
    /// JS `null` (falsy input, number/boolean, or absent).
    None,
    /// `{type: s}` for string statuses.
    Typed(String),
    /// The original object, unchanged (`Object.keys` empty or first key
    /// non-object-valued).
    Object(Value),
    /// `{type: key, ...status[key]}`.
    Spreading { key: String, spread: Value },
}

impl ZedStatus {
    /// The JS-shaped result, including spread key order.
    pub fn to_value(&self) -> Value {
        match self {
            Self::None => Value::Null,
            Self::Typed(s) => {
                let mut out = Map::new();
                out.insert("type".into(), Value::String(s.clone()));
                Value::Object(out)
            }
            Self::Object(v) => v.clone(),
            Self::Spreading { key, spread } => {
                let mut out = Map::new();
                out.insert("type".into(), Value::String(key.clone()));
                if let Some(entries) = spread_entries(spread) {
                    for (k, v) in entries {
                        out.insert(k, v);
                    }
                }
                Value::Object(out)
            }
        }
    }
}

/// `String(v || "").toLowerCase()` for plain JSON. `None` is JS
/// `undefined`; `Some(Null)` is falsy → `""`.
fn lowered_string(v: Option<&Value>) -> String {
    let s = match v {
        Some(v @ Value::String(s)) if truthy(v) => s.clone(),
        Some(v) if truthy(v) => js_string(v),
        _ => String::new(),
    };
    s.to_lowercase()
}

/// JS truthiness on plain JSON.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JS `String(v)` for the plain JSON value kinds. Object coercion (custom
/// `toString`/`valueOf`) is unrepresentable; plain objects →
/// `[object Object]`.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => serde_json::to_string(v).unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `normalizeZedProvider(value, model)` — explicit provider spelling wins,
/// otherwise infer from the model name (`zed.js:46-58`).
///
/// `None` models the JS `undefined` (e.g. a missing catalog `raw.provider`).
pub fn normalize_zed_provider(value: Option<&Value>, model: Option<&Value>) -> ZedProvider {
    let raw = lowered_string(value);
    match raw.as_str() {
        "anthropic" => return ZedProvider::Anthropic,
        "openai" | "open_ai" => return ZedProvider::OpenAi,
        "google" | "gemini" => return ZedProvider::Google,
        "xai" | "x_ai" | "x-ai" => return ZedProvider::XAi,
        _ => {}
    }
    let m = lowered_string(model);
    if m.contains("claude") {
        ZedProvider::Anthropic
    } else if m.contains("gemini") {
        ZedProvider::Google
    } else if m.contains("grok") || m.contains("xai") {
        ZedProvider::XAi
    } else {
        ZedProvider::OpenAi
    }
}

/// JS `String.prototype.trim` whitespace set (includes U+FEFF, excludes
/// U+0085), used by both `trim()` and `trimStart()` in the source.
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| {
        c.is_ascii_whitespace()
            || matches!(
                c,
                '\u{feff}' | '\u{1680}' | '\u{2000}'
                    ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
            )
    })
}

/// `unwrapZedLine(line)` — decode one line of the Zed NDJSON stream
/// (`zed.js:118-135`). A `None` argument models JS `undefined` (which
/// throws on `.replace`).
pub fn unwrap_zed_line(line: Option<&Value>) -> Result<Option<ZedLine>, UnwrapError> {
    let Value::String(line) = line.ok_or(UnwrapError::Undefined)? else {
        return Err(match line {
            Some(Value::Null) => UnwrapError::Null,
            Some(_) => UnwrapError::NotAString,
            None => UnwrapError::Undefined,
        });
    };
    // `line.replace(/\r$/, "")` — exactly one trailing CR, not a trim of all.
    let text = line.strip_suffix('\r').unwrap_or(line);
    let mut text = js_trim(text);
    if text.is_empty() {
        return Ok(None);
    }
    if let Some(rest) = text.strip_prefix("data:") {
        text = js_trim(rest);
    }
    if text == "[DONE]" {
        return Ok(Some(ZedLine::Done));
    }
    let Ok(parsed) = serde_json::from_str::<Value>(text) else {
        return Ok(None);
    };
    if let Value::Object(o) = &parsed
        && truthy(&parsed)
    {
        if let Some(v) = o.get("event") {
            return Ok(Some(ZedLine::Event(v.clone())));
        }
        if let Some(v) = o.get("status") {
            return Ok(Some(ZedLine::Status(v.clone())));
        }
    }
    Ok(Some(ZedLine::Event(parsed)))
}

/// `Object.keys` order: canonical array-index keys ascending, then the
/// remaining keys in insertion order. `serde_json` with `preserve_order`
/// keeps insertion order in the `Map`.
fn first_key_js_order(map: &Map<String, Value>) -> Option<(&str, &Value)> {
    let mut indexed: Option<(u64, &str, &Value)> = None;
    let mut first_rest: Option<(&str, &Value)> = None;
    for (k, v) in map {
        match array_index_key(k) {
            Some(n) if indexed.is_none_or(|(best, _, _)| n < best) => indexed = Some((n, k, v)),
            Some(_) => {}
            None if first_rest.is_none() => first_rest = Some((k, v)),
            None => {}
        }
    }
    indexed.map(|(_, k, v)| (k, v)).or(first_rest)
}

/// Canonical array-index key (JS `ToString(ToUint32(n)) === key`), with
/// `n < 2^32-1`.
fn array_index_key(key: &str) -> Option<u64> {
    if key.is_empty() || (key.len() > 1 && key.starts_with('0')) {
        return None;
    }
    let n = key.parse::<u64>().ok()?;
    (n < u32::MAX as u64).then_some(n)
}

/// `{...src}` object spread over plain JSON: objects use JS key order,
/// arrays spread to index keys; other values (including `null`) spread to
/// nothing but still count as `typeof "object"` in `normalize_status`.
fn spread_entries(src: &Value) -> Option<Vec<(String, Value)>> {
    match src {
        Value::Object(o) => Some(
            first_key_js_order(o)
                .map(|_| {
                    // Reuse JS ordering for the whole map, not just the first key.
                    let mut indexed: Vec<(u64, &String, &Value)> = Vec::new();
                    let mut rest: Vec<(&String, &Value)> = Vec::new();
                    for (k, v) in o {
                        match array_index_key(k) {
                            Some(n) => indexed.push((n, k, v)),
                            None => rest.push((k, v)),
                        }
                    }
                    indexed.sort_by_key(|(n, _, _)| *n);
                    indexed
                        .into_iter()
                        .map(|(_, k, v)| (k.clone(), v.clone()))
                        .chain(rest.into_iter().map(|(k, v)| (k.clone(), v.clone())))
                        .collect()
                })
                .unwrap_or_default(),
        ),
        Value::Array(a) => Some(
            a.iter()
                .enumerate()
                .map(|(i, v)| (i.to_string(), v.clone()))
                .collect(),
        ),
        _ => None,
    }
}

/// `typeof v === "object"` for plain JSON — `null` and arrays count.
fn is_js_object(v: &Value) -> bool {
    matches!(v, Value::Object(_) | Value::Array(_) | Value::Null)
}

/// `normalizeStatus(status)` — normalize a Zed NDJSON status frame
/// (`zed.js:137-146`).
pub fn normalize_status(status: &Value) -> ZedStatus {
    if !truthy(status) {
        return ZedStatus::None;
    }
    if let Value::String(s) = status {
        return ZedStatus::Typed(s.clone());
    }
    if !matches!(status, Value::Object(_) | Value::Array(_)) {
        return ZedStatus::None;
    }
    let keys: Map<String, Value> = match status {
        Value::Object(o) => o.clone(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        _ => unreachable!(),
    };
    if let Some((key, value)) = first_key_js_order(&keys)
        && !key.is_empty()
        && is_js_object(value)
    {
        return ZedStatus::Spreading {
            key: key.to_string(),
            spread: value.clone(),
        };
    }
    ZedStatus::Object(status.clone())
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
#[allow(dead_code)] // NAPI exports are reached from JS, not Rust callers.
mod napi;
#[cfg(feature = "napi-compat")]
#[allow(clippy::collapsible_if)] // Generated scaffold; do not edit port semantics.
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
