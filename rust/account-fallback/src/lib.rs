//! Account cooldown / fallback-decision / model-lock helpers.
//!
//! Real-Rust port of 9router `open-sse/services/accountFallback.js` (all 14
//! function exports), migrated off the rust-anything JS-semantics scaffold.
//! Reference behavior: the preserved original behind the JS wrapper
//! (`js/9router/open-sse/services/accountFallback.js` →
//! `rust/account-fallback/index.cjs`).
//!
//! Semantics, in order (per export):
//! - [`quota_cooldown`]: exponential backoff `min(2000 * 2^(level-1), 300000)`
//!   with `max(0, level-1)`; NaN propagates like JS `Math.min/max`.
//! - [`check_fallback_error`] / the shared [`fallback_decision`]: ordered
//!   `ERROR_RULES` table (provider-gated text substring rules, then status
//!   rules), then request-scoped 4xx, then transient default. See
//!   [`FallbackDecision`] for the sparse result shape.
//! - Time-dependent exports take `now_ms` (epoch milliseconds, like
//!   `Date.now()`) explicitly — the JS adapter injects `Date.now()`.
//! - Timestamps cross as [`Timestamp`] (`EpochMs` ≈ `new Date(number)`,
//!   `Iso` ≈ `new Date(string)` parsed with the V8 ISO/legacy subset in
//!   `src/time.rs`). Values stored inside account/connection records are read
//!   through [`date_get_time_value`] (plain-JSON `new Date(x)` coercion).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (1 863 cases, pinned clock
//! `now_ms = 1_700_000_000_000`) through this API.
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md):
//! - **Numeric/string scalars are typed.** JS coerces arguments (`"3" - 1`,
//!   `String(model)`, `errorText` objects via `JSON.stringify`, BigInt mixing
//!   throws). The typed API takes `f64`/`&str`/`Option<&str>`; callers that
//!   hold untyped JSON should use [`to_number`] for numeric fields. Recorded
//!   cases needing JS coercions are skipped, not failed.
//! - **Plain JSON only.** Wire-marker objects (`$undefined`, `$num`, `$date`,
//!   `$utf16`, `$map`, …) are treated as ordinary objects; `$undefined`
//!   arguments are decoded as `None`/absent where the JS default applies.
//! - **`String(model)` limited to `&str`.** Lone-surrogate model names
//!   (emitted as `$utf16obj` by the scaffold) are unrepresentable; keys are
//!   well-formed UTF-8.
//! - **Error messages are bare V8 text** (no `TypeError:`/`RangeError:`
//!   prefix); the `napi-compat` bridge keeps the prefixed form for the JS
//!   wrapper's error-class restoration.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything port-format
//! scaffold, compiled only under the non-default `napi-compat` feature so
//! `index.cjs` / `js/9router/.../accountFallback.js` keep working during the
//! JS→Rust transition. `src/{time,num}.rs` are shared pure helpers used by
//! both the typed API and the scaffold.

use serde_json::{Map, Value, json};

mod num;
mod time;

pub(crate) use num::js_str_to_number;
pub(crate) use time::{epoch_to_iso, time_clip};

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
// ---- constants -----------------------------------------------------------------

/// Flat-field prefix for model locks on a connection record.
pub const MODEL_LOCK_PREFIX: &str = "modelLock_";
/// Special key used when no model is known (account-level lock).
pub const MODEL_LOCK_ALL: &str = "modelLock___all";
/// Max age (ms) before a stale model lock is force-released.
pub const MODEL_LOCK_TIMEOUT: i64 = 300000;

const BACKOFF_BASE_MS: f64 = 2_000.0;
const BACKOFF_MAX_MS: f64 = 300_000.0;
const BACKOFF_MAX_LEVEL: f64 = 15.0;

const COOLDOWN_LONG_MS: f64 = 120_000.0;
const COOLDOWN_SHORT_MS: f64 = 5_000.0;
const COOLDOWN_MAX_RATE_LIMIT_MS: f64 = 1_800_000.0;
const COOLDOWN_TRANSIENT_MS: f64 = 30_000.0;

// ---- JS-semantics helpers for plain JSON ---------------------------------------
//
// These model JS behavior on values that are already plain `serde_json`
// (no wire markers). Divergences vs. the full JS domain are documented above.

/// JS truthiness for plain JSON: `null`, `false`, `0`, `-0`, `NaN` and `""`
/// are falsy; everything else (including empty arrays/objects) is truthy.
pub fn json_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JS `ToNumber` on plain JSON: `null`→0, bool→0/1, number→itself,
/// string→[`js_str_to_number`], array→`join(",")` then parse, other
/// objects→`NaN` (`"[object Object]"` never parses).
pub fn to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_str_to_number(s),
        Value::Array(items) => js_str_to_number(&js_join_string(items)),
        Value::Object(_) => f64::NAN,
    }
}

/// JS `Array.prototype.join(",")` / `Array#toString` for plain JSON.
fn js_join_string(items: &[Value]) -> String {
    let mut out = String::new();
    for (i, x) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if x.is_null() {
            continue; // null/undefined → empty in join
        }
        out.push_str(&js_to_string(x));
    }
    out
}

/// JS `String(v)` / `${v}` for plain JSON (objects → `"[object Object]"`).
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
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => js_join_string(items),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `obj[key]` read that throws the bare V8 TypeError message on a
/// `null` receiver (undefined receivers are unrepresentable).
fn member_read<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match v {
        Value::Null => Err(format!(
            "Cannot read properties of null (reading '{key}')"
        )),
        Value::Object(o) => Ok(o.get(key)),
        _ => Ok(None),
    }
}

/// Strip the scaffold's `TypeError: `/`RangeError: ` prefix — the typed
/// API reports bare V8 messages (the napi bridge keeps the prefix).
fn bare_v8(e: String) -> String {
    for prefix in ["TypeError: ", "RangeError: "] {
        if let Some(rest) = e.strip_prefix(prefix) {
            return rest.to_string();
        }
    }
    e
}

/// JS `===` on plain JSON (no coercion; distinct objects never equal).
fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        _ => false,
    }
}

/// Canonical array-index key: `"0".."4294967294"` without leading zeros.
fn canonical_index(key: &str) -> Option<u64> {
    if key.is_empty()
        || key.len() > 10
        || !key.bytes().all(|b| b.is_ascii_digit())
        || (key.len() > 1 && key.starts_with('0'))
    {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    (n < 4_294_967_295).then_some(n)
}

/// Own enumerable pairs of `v` in JS own-key order (integer indices
/// ascending, then insertion order). Strings contribute per-character
/// index entries (astral chars collapse to one entry — documented
/// divergence from UTF-16 code units).
fn own_pairs(v: &Value) -> Vec<(String, Value)> {
    let pairs: Vec<(String, Value)> = match v {
        Value::Object(o) => o.iter().map(|(k, val)| (k.clone(), val.clone())).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, val)| (i.to_string(), val.clone()))
            .collect(),
        Value::String(s) => s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect(),
        _ => vec![],
    };
    let (mut idx, rest): (Vec<_>, Vec<_>) = pairs
        .into_iter()
        .partition(|(k, _)| canonical_index(k).is_some());
    idx.sort_by_key(|(k, _)| canonical_index(k));
    idx.extend(rest);
    idx
}

/// `{...v, k1: v1, ...}` — overrides update in place (original key
/// position kept), new keys append.
fn spread_with_overrides(v: &Value, overrides: &[(&str, Value)]) -> Value {
    let mut pairs = own_pairs(v);
    for (key, val) in overrides {
        if let Some(slot) = pairs.iter_mut().find(|(k, _)| k == key) {
            slot.1 = val.clone();
        } else {
            pairs.push((key.to_string(), val.clone()));
        }
    }
    let mut map = Map::new();
    for (k, val) in pairs {
        map.insert(k, val);
    }
    Value::Object(map)
}

/// `Math.max`/`Math.min` on numbers: NaN propagates, ±0 honored.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() && b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    a.max(b)
}

fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    a.min(b)
}

// ---- timestamps -------------------------------------------------------------------

/// A point in time as accepted by the `new Date(x)` paths:
/// `EpochMs` models `new Date(number)` (epoch milliseconds, time-clipped),
/// `Iso` models `new Date(string)` (V8 ISO/legacy `Date.parse` subset).
/// `None` at API boundaries models JS `null`/`undefined`/falsy input.
#[derive(Debug, Clone, PartialEq)]
pub enum Timestamp {
    /// `new Date(number)` — epoch milliseconds.
    EpochMs(f64),
    /// `new Date(string)` — ISO-8601 / V8-legacy date text.
    Iso(String),
}

impl Timestamp {
    /// `new Date(x).getTime()` → epoch ms (`NaN` when unparseable).
    pub fn epoch_ms(&self) -> f64 {
        match self {
            Timestamp::EpochMs(ms) => time_clip(*ms),
            Timestamp::Iso(s) => time::js_date_parse_str(s),
        }
    }
}

/// `new Date(v).getTime()` on a plain-JSON stored value: `null`→0,
/// bool→0/1, number→time clip, string→V8 date parse, array→`join(",")`
/// then parse, other objects→`NaN` (`"[object Object]"` never parses).
/// BigInt/Date-marker coercions are unrepresentable (see crate docs).
pub fn date_get_time_value(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => time_clip(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => time::js_date_parse_str(s),
        Value::Array(items) => time::js_date_parse_str(&js_join_string(items)),
        Value::Object(_) => f64::NAN,
    }
}

// ---- quota cooldown ---------------------------------------------------------------

/// `min(BACKOFF_BASE * 2^max(0, level-1), BACKOFF_MAX)` — the shared
/// exponential-backoff curve used by [`quota_cooldown`] and
/// [`check_fallback_error`]'s `newBackoffLevel` path.
fn cooldown_for_level(level: f64) -> f64 {
    let lvl = js_max(0.0, level - 1.0);
    js_min(BACKOFF_BASE_MS * 2f64.powf(lvl), BACKOFF_MAX_MS)
}

/// `getQuotaCooldown(backoffLevel)` → cooldown in milliseconds.
///
/// JS default `backoffLevel = 0` maps to `0.0`; JS-falsy/NaN levels flow
/// through the same `Math.max`/`Math.min` NaN-propagating math.
pub fn quota_cooldown(backoff_level: f64) -> f64 {
    cooldown_for_level(backoff_level)
}

// ---- fallback decision -------------------------------------------------------------

struct Rule {
    provider: Option<&'static str>,
    text: Option<&'static str>,
    status: Option<i64>,
    cooldown_ms: f64,
    backoff: bool,
    model_scoped: bool,
}

/// Snapshot of `open-sse/config/errorConfig.js` `ERROR_RULES` (values
/// inlined; the file is static config — same table the scaffold ports).
const ERROR_RULES: &[Rule] = &[
    Rule { provider: Some("codex"), text: Some("model is not supported when using codex with a chatgpt account"), status: None, cooldown_ms: COOLDOWN_MAX_RATE_LIMIT_MS, backoff: false, model_scoped: false },
    Rule { provider: Some("codebuddy-intl"), text: Some("request illegal"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: Some("codebuddy-intl"), text: Some("conversation id missing"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: Some("nvidia"), text: Some("degraded"), status: None, cooldown_ms: 900_000.0, backoff: false, model_scoped: true },
    Rule { provider: None, text: Some("no credentials"), status: None, cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: Some("request not allowed"), status: None, cooldown_ms: COOLDOWN_SHORT_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: Some("improperly formed request"), status: None, cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: Some("rate limit"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("too many requests"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("quota exceeded"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("insufficient credit"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("credit balance is too low"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("capacity"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: Some("overloaded"), status: None, cooldown_ms: 0.0, backoff: true, model_scoped: false },
    Rule { provider: None, text: None, status: Some(401), cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: None, status: Some(402), cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: None, status: Some(403), cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: None, status: Some(404), cooldown_ms: COOLDOWN_LONG_MS, backoff: false, model_scoped: false },
    Rule { provider: None, text: None, status: Some(429), cooldown_ms: 0.0, backoff: true, model_scoped: false },
];

/// Result of [`check_fallback_error`] — mirrors the sparse JS object:
/// `shouldFallback`/`cooldownMs` are always present; the remaining keys
/// appear only on the branch that sets them (see [`FallbackDecision::to_value`]).
#[derive(Debug, Clone, PartialEq)]
pub struct FallbackDecision {
    /// `shouldFallback` — "is the CREDENTIAL at fault?" (account rotation).
    pub should_fallback: bool,
    /// `cooldownMs` — cooldown to apply.
    pub cooldown_ms: f64,
    /// `newBackoffLevel` — present only on exponential-backoff hits.
    pub new_backoff_level: Option<f64>,
    /// `modelScoped` — present only on non-backoff text-rule hits
    /// (`Some(false)` is emitted by JS for rules with `model_scoped: false`).
    pub model_scoped: Option<bool>,
    /// `requestScoped` — `Some(true)` only on the request-scoped 4xx branch.
    pub request_scoped: Option<bool>,
}

impl FallbackDecision {
    /// The sparse JS result object (`{"shouldFallback":…,"cooldownMs":…}`
    /// plus the branch-specific key), with JS key order.
    pub fn to_value(&self) -> Value {
        let mut o = Map::new();
        o.insert("shouldFallback".into(), Value::Bool(self.should_fallback));
        o.insert("cooldownMs".into(), number_value(self.cooldown_ms));
        if let Some(level) = self.new_backoff_level {
            o.insert("newBackoffLevel".into(), number_value(level));
        }
        if let Some(scoped) = self.model_scoped {
            o.insert("modelScoped".into(), Value::Bool(scoped));
        }
        if let Some(scoped) = self.request_scoped {
            o.insert("requestScoped".into(), Value::Bool(scoped));
        }
        Value::Object(o)
    }
}

/// `f64` → JSON number preserving integer spelling (`500.0` → `500`).
fn number_value(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

/// Shared decision logic for [`check_fallback_error`] /
/// `applyErrorState`'s internal `checkFallbackError` call.
///
/// `error_text` is the already-lowercased-insensitive haystack: JS
/// lowercases `errorText` (or its `JSON.stringify` for non-strings —
/// unrepresentable here, see crate docs) and substring-matches each rule.
fn fallback_decision(
    status: f64,
    error_text: &str,
    backoff_level: f64,
    provider: Option<&str>,
) -> FallbackDecision {
    let lower = error_text.to_lowercase();

    for rule in ERROR_RULES {
        if let Some(p) = rule.provider
            && provider != Some(p)
        {
            continue;
        }
        // Text rule: `lowerError && lowerError.includes(text)`.
        if let Some(text) = rule.text
            && !lower.is_empty()
            && lower.contains(text)
        {
            if rule.backoff {
                let new_level = js_min(backoff_level + 1.0, BACKOFF_MAX_LEVEL);
                return FallbackDecision {
                    should_fallback: true,
                    cooldown_ms: cooldown_for_level(new_level),
                    new_backoff_level: Some(new_level),
                    model_scoped: None,
                    request_scoped: None,
                };
            }
            return FallbackDecision {
                should_fallback: true,
                cooldown_ms: rule.cooldown_ms,
                new_backoff_level: None,
                model_scoped: Some(rule.model_scoped),
                request_scoped: None,
            };
        }
        // Status rule: `rule.status === status` (strict numeric equality).
        if let Some(rs) = rule.status
            && status == rs as f64
        {
            if rule.backoff {
                let new_level = js_min(backoff_level + 1.0, BACKOFF_MAX_LEVEL);
                return FallbackDecision {
                    should_fallback: true,
                    cooldown_ms: cooldown_for_level(new_level),
                    new_backoff_level: Some(new_level),
                    model_scoped: None,
                    request_scoped: None,
                };
            }
            return FallbackDecision {
                should_fallback: true,
                cooldown_ms: rule.cooldown_ms,
                new_backoff_level: None,
                model_scoped: None,
                request_scoped: None,
            };
        }
    }

    // Request-scoped 4xx: `status >= 400 && status < 500` minus the
    // credential-fault statuses (relational compare → NaN fails both).
    let excluded = status == 401.0 || status == 402.0 || status == 403.0 || status == 429.0;
    if status >= 400.0 && status < 500.0 && !excluded {
        return FallbackDecision {
            should_fallback: false,
            cooldown_ms: 0.0,
            new_backoff_level: None,
            model_scoped: None,
            request_scoped: Some(true),
        };
    }

    FallbackDecision {
        should_fallback: true,
        cooldown_ms: COOLDOWN_TRANSIENT_MS,
        new_backoff_level: None,
        model_scoped: None,
        request_scoped: None,
    }
}

/// `checkFallbackError(status, errorText, backoffLevel = 0, provider = null)`.
///
/// `status` is the HTTP status as a number (JS relational/`===` semantics
/// on `f64`; string/BigInt statuses are unrepresentable — use [`to_number`]
/// at untyped boundaries). `provider` gates the provider-specific rules;
/// pass `None` for `null`/absent — any non-matching value behaves
/// identically in JS (`===` fails either way).
pub fn check_fallback_error(
    status: f64,
    error_text: &str,
    backoff_level: f64,
    provider: Option<&str>,
) -> FallbackDecision {
    fallback_decision(status, error_text, backoff_level, provider)
}

// ---- account availability ---------------------------------------------------------

/// `isAccountUnavailable(unavailableUntil)` → `true` while the cooldown
/// is still in the future. `None` models JS falsy input (`null`,
/// `undefined`, `0`, `""`, `false`) → always `false`.
pub fn is_account_unavailable(unavailable_until: Option<&Timestamp>, now_ms: f64) -> bool {
    let Some(until) = unavailable_until else {
        return false;
    };
    until.epoch_ms() > now_ms
}

/// `getUnavailableUntil(cooldownMs)` → ISO-8601 timestamp
/// `now_ms + cooldown_ms` (`new Date(...).toISOString()`).
///
/// `Err("Invalid time value")` when the sum is outside the valid Date
/// range (V8 `RangeError` message, bare).
pub fn get_unavailable_until(cooldown_ms: f64, now_ms: f64) -> Result<String, String> {
    let ms = time_clip(now_ms + cooldown_ms);
    epoch_to_iso(ms).map_err(bare_v8)
}

/// `getEarliestRateLimitedUntil(accounts)` → earliest still-active
/// `rateLimitedUntil` as an ISO string, `None` when none is active.
///
/// Iterates account records; each element's `rateLimitedUntil` member is
/// read with JS truthiness then `new Date(x).getTime()` coercion
/// ([`date_get_time_value`]). A `null` element throws the bare V8
/// TypeError, matching `acc.rateLimitedUntil` on `null`.
pub fn get_earliest_rate_limited_until(
    accounts: &[Value],
    now_ms: f64,
) -> Result<Option<String>, String> {
    let mut earliest: Option<f64> = None;
    for acc in accounts {
        let rl = member_read(acc, "rateLimitedUntil")?;
        let Some(rl) = rl else { continue };
        if !json_truthy(rl) {
            continue;
        }
        let until = date_get_time_value(rl);
        // `until <= now` → skip (NaN comparison is false → does NOT skip).
        if until <= now_ms {
            continue;
        }
        // `!earliest || until < earliest` — JS falsy: None | 0 | NaN.
        let take = match earliest {
            None => true,
            Some(e) => e == 0.0 || e.is_nan() || until < e,
        };
        if take {
            earliest = Some(until);
        }
    }
    match earliest {
        Some(e) if !(e == 0.0 || e.is_nan()) => Ok(Some(epoch_to_iso(e).map_err(bare_v8)?)),
        _ => Ok(None),
    }
}

/// `formatRetryAfter(rateLimitedUntil)` → `"reset after 2h 5m 3s"` style
/// string, `""` for falsy input, `"reset after 0s"` when already elapsed.
/// Unparseable timestamps yield `"reset after NaNs"` exactly like JS
/// (`Math.ceil(NaN)` → `NaN` parts).
pub fn format_retry_after(unavailable_until: Option<&Timestamp>, now_ms: f64) -> String {
    let Some(until) = unavailable_until else {
        return String::new();
    };
    let diff_ms = until.epoch_ms() - now_ms;
    if diff_ms <= 0.0 {
        return "reset after 0s".into();
    }
    let total_sec = (diff_ms / 1000.0).ceil();
    let h = (total_sec / 3600.0).floor();
    let m = (total_sec % 3600.0 / 60.0).floor();
    let s = total_sec % 60.0;
    let mut parts: Vec<String> = vec![];
    if h > 0.0 {
        parts.push(format!("{}h", js_bridge::js::number_to_string(h)));
    }
    if m > 0.0 {
        parts.push(format!("{}m", js_bridge::js::number_to_string(m)));
    }
    if s > 0.0 || parts.is_empty() {
        parts.push(format!("{}s", js_bridge::js::number_to_string(s)));
    }
    format!("reset after {}", parts.join(" "))
}

// ---- model locks -------------------------------------------------------------------

/// `getModelLockKey(model)` → `"modelLock_<model>"`, or
/// [`MODEL_LOCK_ALL`] for JS-falsy models (`None`/empty string).
/// Non-string JS models (`String(42)` → `"42"`) are unrepresentable —
/// stringify at the boundary if needed.
pub fn model_lock_key(model: Option<&str>) -> String {
    match model {
        Some(m) if !m.is_empty() => format!("{MODEL_LOCK_PREFIX}{m}"),
        _ => MODEL_LOCK_ALL.to_string(),
    }
}

fn lock_key(model: Option<&str>) -> String {
    model_lock_key(model)
}

/// `isModelLockActive(connection, model)` → `true` while the model lock
/// (or the account-level `modelLock___all` fallback) is unexpired.
///
/// `connection` is the flat connection record (`modelLock_*` fields).
/// `null` connection throws the bare V8 TypeError; primitive connections
/// read as `undefined` members → `false`.
pub fn is_model_lock_active(
    connection: &Value,
    model: Option<&str>,
    now_ms: f64,
) -> Result<bool, String> {
    let key = lock_key(model);
    // `connection[key] || connection[MODEL_LOCK_ALL]`
    let first = member_read(connection, &key)?;
    let expiry = match first {
        Some(v) if json_truthy(v) => Some(v.clone()),
        _ => member_read(connection, MODEL_LOCK_ALL)?.cloned(),
    };
    let Some(expiry) = expiry else {
        return Ok(false);
    };
    if !json_truthy(&expiry) {
        return Ok(false);
    }
    Ok(date_get_time_value(&expiry) > now_ms)
}

/// `getEarliestModelLockUntil(connection)` → earliest still-active
/// `modelLock_*` expiry as ISO, `None` when none is active.
/// Falsy connections → `None`; non-object truthy connections have no
/// `modelLock_` keys → `None` (JS `Object.entries` on primitives yields
/// no matching keys either).
pub fn get_earliest_model_lock_until(
    connection: &Value,
    now_ms: f64,
) -> Result<Option<String>, String> {
    if !json_truthy(connection) {
        return Ok(None);
    }
    let Value::Object(o) = connection else {
        return Ok(None);
    };
    let mut earliest: Option<f64> = None;
    for (key, val) in o.iter() {
        if !key.starts_with(MODEL_LOCK_PREFIX) || !json_truthy(val) {
            continue;
        }
        let t = date_get_time_value(val);
        if t <= now_ms {
            continue;
        }
        let take = match earliest {
            None => true,
            Some(e) => e == 0.0 || e.is_nan() || t < e,
        };
        if take {
            earliest = Some(t);
        }
    }
    match earliest {
        Some(e) if !(e == 0.0 || e.is_nan()) => Ok(Some(epoch_to_iso(e).map_err(bare_v8)?)),
        _ => Ok(None),
    }
}

/// `buildModelLockUpdate(model, cooldownMs)` → `(key, iso-expiry)` for
/// the flat `modelLock_*` field. `Err("Invalid time value")` when
/// `now_ms + cooldown_ms` is outside the valid Date range.
pub fn build_model_lock_update(
    model: Option<&str>,
    cooldown_ms: f64,
    now_ms: f64,
) -> Result<(String, String), String> {
    let key = lock_key(model);
    let ms = time_clip(now_ms + cooldown_ms);
    let iso = epoch_to_iso(ms).map_err(bare_v8)?;
    Ok((key, iso))
}

/// `buildClearModelLocksUpdate(connection)` → object mapping every
/// `modelLock_*` key to `null`. `null` connection throws
/// `"Cannot convert undefined or null to object"` (bare V8 TypeError).
pub fn build_clear_model_locks_update(connection: &Value) -> Result<Value, String> {
    if connection.is_null() {
        return Err("Cannot convert undefined or null to object".into());
    }
    let mut out = Map::new();
    if let Value::Object(o) = connection {
        for (key, _) in o.iter() {
            if key.starts_with(MODEL_LOCK_PREFIX) {
                out.insert(key.clone(), Value::Null);
            }
        }
    }
    Ok(Value::Object(out))
}

// ---- account filtering / state -----------------------------------------------------

/// `filterAvailableAccounts(accounts, excludeId)` → accounts not in
/// cooldown and not matching `exclude_id`.
///
/// `exclude_id` uses JS `===` against each account's `id`; pass `None`
/// for `null`/absent/falsy exclusion (JS only excludes on truthy
/// `excludeId`). A `null` account element throws the bare V8 TypeError
/// on `acc.id` / `acc.rateLimitedUntil` access.
pub fn filter_available_accounts(
    accounts: &[Value],
    exclude_id: Option<&Value>,
    now_ms: f64,
) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for acc in accounts {
        if let Some(exclude) = exclude_id
            && json_truthy(exclude)
        {
            let id = member_read(acc, "id")?;
            if let Some(id) = id
                && strict_eq(id, exclude)
            {
                continue;
            }
        }
        let rl = member_read(acc, "rateLimitedUntil")?;
        if let Some(rl) = rl
            && json_truthy(rl)
        {
            let until = date_get_time_value(rl);
            if until > now_ms {
                continue;
            }
        }
        out.push(acc.clone());
    }
    Ok(out)
}

/// `resetAccountState(account)` → account with cooldown cleared:
/// `{rateLimitedUntil: null, backoffLevel: 0, lastError: null,
/// status: "active"}` spread over the original (own-key order kept).
/// Falsy accounts echo back unchanged.
pub fn reset_account_state(account: &Value) -> Value {
    if !json_truthy(account) {
        return account.clone();
    }
    spread_with_overrides(
        account,
        &[
            ("rateLimitedUntil", Value::Null),
            ("backoffLevel", json!(0)),
            ("lastError", Value::Null),
            ("status", json!("active")),
        ],
    )
}

/// `applyErrorState(account, status, errorText)` → account with the
/// fallback decision applied: `rateLimitedUntil` (ISO or `null`),
/// `backoffLevel`, `lastError {status, message, timestamp}` and
/// `status: "error"`.
///
/// `status`/`error_text` feed the decision AND are stored in `lastError`
/// (JS stores the raw args; here `status` is stored as a JSON number —
/// non-numeric JS statuses are unrepresentable). `Err` propagates the
/// bare V8 `RangeError` ("Invalid time value") for out-of-range dates.
pub fn apply_error_state(
    account: &Value,
    status: f64,
    error_text: &str,
    now_ms: f64,
) -> Result<Value, String> {
    if !json_truthy(account) {
        return Ok(account.clone());
    }
    let backoff_level = match member_read(account, "backoffLevel")? {
        Some(v) if json_truthy(v) => v.clone(),
        _ => json!(0),
    };
    // `checkFallbackError(status, errorText, backoffLevel)` — provider null.
    let fb = fallback_decision(status, error_text, to_number(&backoff_level), None);
    let cooldown_ms = fb.cooldown_ms;
    let new_backoff = match fb.new_backoff_level {
        Some(level) => number_value(level),
        None => backoff_level,
    };
    let rate_limited = if cooldown_ms > 0.0 {
        let ms = time_clip(now_ms + cooldown_ms);
        Value::String(epoch_to_iso(ms).map_err(bare_v8)?)
    } else {
        Value::Null
    };
    let timestamp = epoch_to_iso(now_ms).map_err(bare_v8)?;
    let mut last_error = Map::new();
    last_error.insert("status".into(), number_value(status));
    last_error.insert("message".into(), Value::String(error_text.to_string()));
    last_error.insert("timestamp".into(), Value::String(timestamp));
    Ok(spread_with_overrides(
        account,
        &[
            ("rateLimitedUntil", rate_limited),
            ("backoffLevel", new_backoff),
            ("lastError", Value::Object(last_error)),
            ("status", json!("error")),
        ],
    ))
}
