//! OAuth token-refresh helpers — `classifyOAuthRefreshError` and
//! `refreshZedToken`.
//!
//! Real-Rust port of the pure/sync remainder of
//! `open-sse/services/tokenRefresh/` (`providers.js`), migrated off the
//! rust-anything JS-semantics scaffold.
//!
//! API boundary:
//! - `classify_o_auth_refresh_error(error_text: Option<&str>,
//!   status: Option<f64>) -> Value` — classifies a failed OAuth refresh
//!   into `{status, code, description, permanent}`. `error_text` is the
//!   raw provider error body (JSON text); `status` is the HTTP status.
//!   Both map the JS `""`/`0` defaults to `None`.
//! - `refresh_zed_token() -> Value` — Zed's refresh is a JS-side no-op
//!   returning `null` (kept for signature parity).
//!
//! Everything else in `providers.js` stays JS-side (`js_only` in
//! `rust-anything.json`): every `refresh*Token` provider call does
//! async `fetch`/`proxyAwareFetch` network IO with module-level token
//! caches, dynamic imports, `Date.now`/`AbortSignal` timeouts, and
//! `dedupRefresh` holds callback + module `Map` state. Those exports
//! remain in `index.cjs`; see `src/port.rs` stubs under `napi-compat`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (223 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`error_text: Option<&str>`** — JS `JSON.parse` stringifies any
//!   non-string `errorText`; the typed API takes the string directly.
//!   Corpus args that are objects/numbers are skipped in replay.
//! - **`status: Option<f64>`** — JS echoes whatever `status` it was
//!   given (any JSON value); the typed API takes a number (`None` →
//!   the JS `0` default). Non-finite `f64` serializes as `null`
//!   (`serde_json` cannot represent NaN/Infinity; the corpus's
//!   `{"$num":…}` markers are skipped in replay).
//! - **`JSON.parse` edge cases** (lone `\uXXXX` surrogates, f64-overflow
//!   literals, `__proto__` keys) can diverge from V8 — flagged in
//!   `port.rs`; plain JSON callers are unaffected.
//!
//! ## Transition artifacts
//!
//! `src/{js,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::{Map, Value, json};

/// Port of `classifyOAuthRefreshError` (`providers.js:236`).
///
/// `error_text`: the raw provider error body — parsed as JSON when
/// non-empty (`errorText ? JSON.parse(errorText) : null`, parse
/// failures → `null`, matching the JS try/catch). `status`: the HTTP
/// status echoed into the result (`None` → `0`, the JS default).
pub fn classify_o_auth_refresh_error(
    error_text: Option<&str>,
    status: Option<f64>,
) -> Value {
    // `errorText ? JSON.parse(errorText) : null` inside try/catch.
    let parsed = match error_text {
        Some(t) if !t.is_empty() => serde_json::from_str::<Value>(t).unwrap_or(Value::Null),
        _ => Value::Null,
    };

    let error = prop(&parsed, "error");
    // `parsed?.error?.code` — `.code` only exists on object receivers.
    let error_code = error.and_then(|e| prop(e, "code"));
    let p_error_code = prop(&parsed, "error_code");
    let empty = Value::String(String::new());

    // `error?.code || error || parsed?.error_code || ""`.
    let code = or_chain(
        &[error_code, error, p_error_code, Some(&empty)],
        &empty,
    );

    // `parsed?.error_description || parsed?.message || errorText || ""`.
    let error_text_v = error_text
        .filter(|t| !t.is_empty())
        .map(|t| Value::String(t.to_string()));
    let description = or_chain(
        &[
            prop(&parsed, "error_description"),
            prop(&parsed, "message"),
            error_text_v.as_ref(),
            Some(&empty),
        ],
        &empty,
    );

    let combined = format!(
        "{} {}",
        js_to_string(&code),
        js_to_string(&description)
    )
    .to_lowercase();
    let permanent = [
        "refresh_token_expired",
        "refresh_token_reused",
        "refresh_token_invalidated",
        "invalid_grant",
    ]
    .iter()
    .any(|m| combined.contains(m));

    let mut out = Map::new();
    // `status` echoes the raw JS value; `serde_json` maps non-finite
    // f64 to null (documented divergence).
    out.insert("status".into(), js_number_value(status.unwrap_or(0.0)));
    out.insert("code".into(), code);
    out.insert("description".into(), description);
    out.insert("permanent".into(), Value::Bool(permanent));
    Value::Object(out)
}

/// Port of `refreshZedToken` (`providers.js:693`) — always `null`.
pub fn refresh_zed_token() -> Value {
    Value::Null
}

// ---- plain-JSON JS-semantics helpers -----------------------------------------

/// `obj[key]` on a plain JSON object; `None` for non-objects/missing.
fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    obj.as_object().and_then(|o| o.get(key))
}

/// JS truthiness over plain JSON: `null`, `false`, `0`, `""` are falsy;
/// objects/arrays are always truthy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JSON number that round-trips like the JS original: integral values
/// serialize as integers (`1`, not `1.0`); non-finite f64 → `null`
/// (`serde_json` cannot represent NaN/Infinity — documented divergence).
fn js_number_value(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e18 {
        return json!(x as i64);
    }
    serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null)
}

/// `a || b || … || fallback` — first JS-truthy candidate, else `fallback`.
fn or_chain<'a>(cands: &[Option<&'a Value>], fallback: &'a Value) -> Value {
    for c in cands.iter().flatten() {
        if js_truthy(c) {
            return (*c).clone();
        }
    }
    fallback.clone()
}

/// `String(v)` for the template literal `` `${code} ${description}` ``:
/// strings as-is, numbers via JS `Number::toString`, `null` → `"null"`,
/// booleans → `"true"`/`"false"`, arrays → `Array#toString`
/// (`,`-join, nullish elements → `""`), other objects →
/// `"[object Object]"`.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => {
            if *b {
                "true".into()
            } else {
                "false".into()
            }
        }
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JS `Number.prototype.toString()` (what `${n}` and `String(n)` print):
/// `1e+21`, `5e-324`, `0` for `-0`, `NaN`, `Infinity`, and the shortest
/// digits that read back as the same number. Copied verbatim from the
/// scaffold's `src/js.rs` (same implementation used across crates).
fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 9007199254740992.0 {
        return (x as i64).to_string();
    }
    let json = serde_json::to_string(&x).unwrap_or_default();
    let (sign, json) = match json.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", json.as_str()),
    };
    let (mantissa, exponent) = match json.find(['e', 'E']) {
        Some(i) => (&json[..i], json[i + 1..].parse::<i64>().unwrap_or(0)),
        None => (json, 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{int}{frac}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let n = int.len() as i64 - lead as i64 + exponent;
    let mut out = String::with_capacity(digits.len() + 8);
    out.push_str(sign);
    if k <= n && n <= 21 {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', (n - k) as usize));
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-n) as usize));
        out.push_str(digits);
    } else {
        let e = n - 1;
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.abs().to_string());
    }
    out
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
