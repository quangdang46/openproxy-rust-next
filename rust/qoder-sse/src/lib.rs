//! Qoder SSE usage canonicalization — `canonicalizeQoderUsage`.
//!
//! Real-Rust port of the one ported export of 9router
//! `open-sse/shared/qoder/sse.js`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the JS wrapper at
//! `js/9router/open-sse/shared/qoder/sse.js`.
//!
//! Semantics, mirroring the recorded JS original
//! (`canonicalizeQoderUsage(usage)`):
//! - Returns `None` (JS `null`) unless `usage` is a truthy plain object
//!   (arrays and primitives → `null`).
//! - `prompt`/`completion` are `Number()` of
//!   `prompt_tokens ?? input_tokens` / `completion_tokens ??
//!   output_tokens` — `??` skips `null` **and** absent; `Number()`
//!   coercion applies (numeric strings, booleans, arrays join, `null`
//!   → `0` where reached directly); non-finite → treated as absent.
//!   Both absent → `null`.
//! - Output always carries `prompt_tokens`, `completion_tokens`
//!   (`num || 0`, `-0` normalized), `total_tokens`
//!   (`num(usage.total_tokens) ?? prompt + completion` — note
//!   `total_tokens: null` coerces to `0`, it does NOT fall back).
//! - `cached_tokens` is `num(details.cached_tokens ?? usage.cached_tokens
//!   ?? usage.prompt_cache_hit_tokens ?? cache_read_input_tokens)` and is
//!   emitted top-level **and** inside `prompt_tokens_details`.
//! - `cache_creation_tokens` is `num(details.cache_creation_tokens ??
//!   usage.cache_creation_input_tokens)` and is emitted **only** inside
//!   `prompt_tokens_details`.
//! - `prompt_tokens_details` is emitted only when the spread result is
//!   non-empty; `completion_tokens_details` is echoed verbatim when
//!   truthy object-or-array; `reasoning_tokens` is
//!   `num(usage.reasoning_tokens ?? usage.completion_tokens_details
//!   ?.reasoning_tokens)`.
//!
//! `prompt_tokens_details`/`completion_tokens_details` are
//! `serde_json::Value` because the JS original spreads/echoes arbitrary
//! provider JSON verbatim — a genuine arbitrary-JSON boundary.
//!
//! `createQoderSseCoalescer` and the rest of the module stay JS-only
//! (stream/encoder state machine — `js_only` in
//! `rust-anything.json`).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (12 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics the small corpus
//! under-covers.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, …) are a
//!   rust-anything wire-encoding artifact; the typed API treats them as
//!   ordinary objects. Cases containing them are skipped and counted.
//! - **`Number()` edge cases.** `js_string_to_number` mirrors the
//!   scaffold's port (Rust `trim` + `i128` radix parse); exotic hex
//!   magnitudes and JS-whitespace forms (U+FEFF) can diverge —
//!   unreachable with real provider payloads.
//! - **`undefined` own-properties** cannot appear in plain JSON;
//!   absent members model JS `undefined` throughout.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/qoder/sse.js` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value};

/// Canonicalized Qoder usage — the OpenAI `usage` shape
/// `stream.js`/the Claude translator consume.
#[derive(Debug, Clone, PartialEq)]
pub struct CanonicalUsage {
    pub prompt_tokens: f64,
    pub completion_tokens: f64,
    pub total_tokens: f64,
    /// `cached_tokens` — emitted top-level only when `Some`.
    pub cached_tokens: Option<f64>,
    /// `prompt_tokens_details` — the spread details object (with
    /// `cached_tokens`/`cache_creation_tokens` folded in); `None` when
    /// empty, matching JS omission.
    pub prompt_tokens_details: Option<Value>,
    /// `completion_tokens_details` — echoed verbatim.
    pub completion_tokens_details: Option<Value>,
    pub reasoning_tokens: Option<f64>,
}

impl CanonicalUsage {
    /// The JS-shaped `usage` object (key order matches the original's
    /// insertion order; numbers render as JS numbers — integral values
    /// as integers).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("prompt_tokens".into(), js_num(self.prompt_tokens));
        m.insert("completion_tokens".into(), js_num(self.completion_tokens));
        m.insert("total_tokens".into(), js_num(self.total_tokens));
        if let Some(c) = self.cached_tokens {
            m.insert("cached_tokens".into(), js_num(c));
        }
        if let Some(d) = &self.prompt_tokens_details {
            m.insert("prompt_tokens_details".into(), d.clone());
        }
        if let Some(d) = &self.completion_tokens_details {
            m.insert("completion_tokens_details".into(), d.clone());
        }
        if let Some(r) = self.reasoning_tokens {
            m.insert("reasoning_tokens".into(), js_num(r));
        }
        Value::Object(m)
    }
}

/// A finite JS number as `serde_json::Value` — integral values within
/// 2^53 serialize as integers (what `JSON.stringify` produces for the
/// JS original's numbers).
fn js_num(n: f64) -> Value {
    debug_assert!(n.is_finite());
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// JS truthiness on plain JSON.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj.key` / `obj?.key` — objects only; primitives yield `undefined`.
/// Keeps `null` (the `?.`/direct-access distinction matters for `num`).
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `obj.key ?? …` operand — skips `null` AND absent (`undefined`).
fn prop_nullish<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    prop(v, key).filter(|x| !x.is_null())
}

/// First non-nullish (`??`) of the named props.
fn first_nullish<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    for k in keys {
        if let Some(p) = prop_nullish(v, k) {
            return Some(p);
        }
    }
    None
}

/// `Number(v)` — finite number or `None` (JS `NaN`/`Infinity` → the
/// `num()` wrapper's `null`). `None` input = JS `undefined`.
fn js_to_number(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    let n = match v {
        // `Number(null)` is 0 — reached via direct (non-`??`) reads.
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_string_to_number(s),
        Value::Array(_) => {
            // `Number(array)` = `Number(array.join(","))` — elements
            // stringify, null/undefined become empty.
            let joined = v
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| match x {
                            Value::Null => String::new(),
                            other => js_string(other),
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            js_string_to_number(&joined)
        }
        _ => f64::NAN,
    };
    if n.is_finite() {
        Some(n)
    } else {
        None
    }
}

/// JS `Number(string)`.
fn js_string_to_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    // Hex / binary / octal literals — no sign allowed before the prefix
    // (`Number("-0x10")` is NaN in JS).
    let radix_parsed = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i128::from_str_radix(h, 16).ok().map(|v| v as f64)
    } else if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        i128::from_str_radix(b, 2).ok().map(|v| v as f64)
    } else if let Some(o) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        i128::from_str_radix(o, 8).ok().map(|v| v as f64)
    } else {
        None
    };
    if let Some(v) = radix_parsed {
        return v;
    }
    // Decimal: optional sign, then the usual float grammar.
    let (neg, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    match rest.parse::<f64>() {
        Ok(v) => {
            if neg {
                -v
            } else {
                v
            }
        }
        Err(_) => f64::NAN,
    }
}

/// JS `String(v)` for the values array-join can carry.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(), // join maps null → ""
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => js_num_or_nan_string(v),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// V8 `Number::toString` for finite numbers inside join contexts.
fn js_num_or_nan_string(v: &Value) -> String {
    match v.as_f64() {
        Some(n) if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 => {
            (n as i64).to_string()
        }
        Some(n) => serde_json::to_string(&n).unwrap_or_default(),
        None => "NaN".to_string(),
    }
}

/// `num(v)` from the source: `Number(v)` kept only when finite.
fn num(v: Option<&Value>) -> Option<f64> {
    js_to_number(v)
}

/// `{...src}` object spread: objects copy entries; arrays spread to
/// index keys; anything else yields `{}`.
fn spread_object(src: Option<&Value>) -> Map<String, Value> {
    let mut out = Map::new();
    match src {
        Some(Value::Object(m)) => {
            for (k, v) in m {
                out.insert(k.clone(), v.clone());
            }
        }
        Some(Value::Array(a)) => {
            for (i, v) in a.iter().enumerate() {
                out.insert(i.to_string(), v.clone());
            }
        }
        _ => {}
    }
    out
}

/// Canonicalize a Qoder/OpenAI usage object.
///
/// Port of `canonicalizeQoderUsage`
/// (`open-sse/shared/qoder/sse.js`). `usage` is the decoded provider
/// usage JSON; `None` models the JS `null` return.
pub fn canonicalize_qoder_usage(usage: &Value) -> Option<CanonicalUsage> {
    // `!usage || typeof usage !== "object" || Array.isArray(usage)` → null.
    if !js_truthy(usage) || !matches!(usage, Value::Object(_)) {
        return None;
    }

    let prompt = num(first_nullish(usage, &["prompt_tokens", "input_tokens"]));
    let completion = num(first_nullish(
        usage,
        &["completion_tokens", "output_tokens"],
    ));
    if prompt.is_none() && completion.is_none() {
        return None;
    }

    // `(usage.prompt_tokens_details && typeof === "object") ? {...} : {}`
    // — arrays are `typeof "object"` and spread to index keys.
    let details_src = prop(usage, "prompt_tokens_details")
        .filter(|v| js_truthy(v) && matches!(v, Value::Object(_) | Value::Array(_)));
    let mut details = spread_object(details_src);

    // `??` picks the raw value first; `num()` coerces once — a
    // present-but-non-numeric value must NOT fall through.
    let details_value = Value::Object(details.clone());
    let cached_raw = prop_nullish(&details_value, "cached_tokens")
        .or_else(|| {
            first_nullish(
                usage,
                &[
                    "cached_tokens",
                    "prompt_cache_hit_tokens",
                    "cache_read_input_tokens",
                ],
            )
        });
    let cached = num(cached_raw);
    let cache_creation_raw =
        prop_nullish(&details_value, "cache_creation_tokens")
        .or_else(|| prop_nullish(usage, "cache_creation_input_tokens"));
    let cache_creation = num(cache_creation_raw);

    // `prompt || 0` / `completion || 0`: num() already yields
    // number-or-null; normalize -0 to +0 as JS `||` does.
    let prompt_tokens = match prompt {
        Some(p) if p != 0.0 => p,
        _ => 0.0,
    };
    let completion_tokens = match completion {
        Some(c) if c != 0.0 => c,
        _ => 0.0,
    };

    // `total_tokens: num(usage.total_tokens) ?? (prompt + completion)` —
    // `prop` (not `prop_nullish`): `null` reaches `num` → `Number(null)`
    // = 0, it does NOT fall back.
    let total = num(prop(usage, "total_tokens"))
        .unwrap_or(prompt_tokens + completion_tokens);

    if let Some(c) = cached {
        details.insert("cached_tokens".into(), js_num(c));
    }
    if let Some(cc) = cache_creation {
        details.insert("cache_creation_tokens".into(), js_num(cc));
    }
    let details_value = if details.is_empty() {
        None
    } else {
        Some(Value::Object(details))
    };

    // `usage.completion_tokens_details && typeof === "object"` → as-is.
    let completion_details = prop(usage, "completion_tokens_details")
        .filter(|v| js_truthy(v) && matches!(v, Value::Object(_) | Value::Array(_)))
        .cloned();

    // `usage.reasoning_tokens ?? usage.completion_tokens_details
    //   ?.reasoning_tokens` — `?.` keeps null (num(null) = 0).
    let ctd = prop(usage, "completion_tokens_details").unwrap_or(&Value::Null);
    let reasoning_raw =
        prop_nullish(usage, "reasoning_tokens").or_else(|| prop(ctd, "reasoning_tokens"));
    let reasoning = num(reasoning_raw);

    Some(CanonicalUsage {
        prompt_tokens,
        completion_tokens,
        total_tokens: total,
        cached_tokens: cached,
        prompt_tokens_details: details_value,
        completion_tokens_details: completion_details,
        reasoning_tokens: reasoning,
    })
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
