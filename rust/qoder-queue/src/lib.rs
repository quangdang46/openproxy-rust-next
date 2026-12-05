//! Qoder upstream queue helpers — real-Rust port of the sync exports of
//! 9router `open-sse/shared/qoder/queue.js`, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! adapter at `js/9router/open-sse/shared/qoder/queue.js` (the
//! env-reading `qoderQueueMaxWaitMs` and `qoderQueueStatusUrl` stay
//! JS-side and are not part of this crate).
//!
//! Semantics, mirroring the recorded JS original:
//! - [`parse_qoder_queue_info`] walks the input (a JSON string is
//!   `JSON.parse`d first when it starts with `{`/`[`; objects/arrays
//!   are BFS-traversed through the nested keys `error`, `data`,
//!   `body`, `message`, `cause`, `result`, `payload`, and JSON-encoded
//!   strings under those keys are parsed too) and extracts the first
//!   non-`undefined` value per field: `code`/`subCode`/`modelKey`/
//!   `queueType` as trimmed non-blank strings, `isQueued`/
//!   `serviceAvailable` as strict booleans or exact `"true"`/`"false"`
//!   strings, `queueCount`/`retryAfterSeconds`/`waitTime` as finite
//!   numbers or `^-?\d+(\.\d+)?$` numeric strings. The result is `Some`
//!   only when the queued predicate holds (`isQueued === true ||
//!   serviceAvailable === false || subCode === "RESOURCE_LIMIT" ||
//!   code === "10605"`), else `None`.
//! - [`is_qoder_queued_body`] is `parse_qoder_queue_info(...).is_some()`.
//! - [`parse_qoder_queue_status`] reads the same fields off the root
//!   object only (no BFS) and requires a strict-boolean `isQueued`.
//! - [`compute_qoder_queue_delay_ms`] — `(retryAfterSeconds ??
//!   waitTime) * 1000` ms, default 30_000, floored at 30_000 when
//!   `fromStatus`, clamped to [15_000, 60_000].
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (135 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics (the recorded
//! corpus never produces a non-null `parseQoderQueueInfo`/`Status`
//! result, so the positive extraction paths are unit-tested).
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`, `{"$aliasproto":…}`) are a
//!   rust-anything transport artifact; the typed API treats them as
//!   ordinary objects. Recorded cases containing markers are skipped
//!   and counted.
//! - **`undefined` fields** model as `None`; the JS result object
//!   always carries all keys (with `undefined` values), while the
//!   typed structs expose `Option` fields and [`QoderQueueInfo::
//!   to_value`] emits `null` for `None`.
//! - **`compute_qoder_queue_delay_ms` hints** are typed `Option<f64>`
//!   — JS additionally accepts numeric *strings* via `toNumber`; the
//!   recorded replay extracts them through the same coercion before
//!   calling the typed API. The `{fromStatus}` options object is a
//!   plain `bool` (JS `null` options raise a destructuring TypeError —
//!   unrepresentable; recorded as an error case).
//! - **`isQoderQueuedBody`/`parse*` never throw** in the original, so
//!   the typed API returns plain values, not `Result`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/qoder/queue.js` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use regex::Regex;
use serde_json::{Map, Value};
use std::collections::{HashSet, VecDeque};
use std::sync::LazyLock;

static RE_NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?\d+(?:\.\d+)?$").unwrap());

const QODER_QUEUE_CODE: &str = "10605";
const DEFAULT_RETRY_MS: f64 = 30_000.0;
const MIN_RETRY_MS: f64 = 15_000.0;
const MAX_RETRY_MS: f64 = 60_000.0;
const STATUS_HINT_FLOOR_MS: f64 = 30_000.0;
const NESTED_KEYS: [&str; 7] = [
    "error", "data", "body", "message", "cause", "result", "payload",
];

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

/// `v !== null && typeof v === "object" && !Array.isArray(v)`.
fn is_plain_object(v: &Value) -> bool {
    matches!(v, Value::Object(_))
}

/// `obj[key]` member access.
fn get<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `toNumber(v)` — finite number or numeric string, else `None`
/// (JS `undefined`).
fn to_number(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    match v {
        Value::Number(n) => {
            let f = n.as_f64()?;
            if f.is_finite() {
                Some(f)
            } else {
                None
            }
        }
        Value::String(s) => {
            let t = s.trim();
            if RE_NUM.is_match(t) {
                t.parse::<f64>().ok()
            } else {
                None
            }
        }
        _ => None,
    }
}

/// `toString(v)` — non-blank string trimmed, else `None`.
fn to_js_string(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        _ => None,
    }
}

/// `toBool(v)` — strict booleans and exact `"true"`/`"false"` strings.
fn to_bool(v: Option<&Value>) -> Option<bool> {
    match v {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) if s == "true" => Some(true),
        Some(Value::String(s)) if s == "false" => Some(false),
        _ => None,
    }
}

/// `tryParse(value)` — JSON.parse of strings starting with `{` or `[`
/// that yield an object or array.
fn try_parse(value: &Value) -> Option<Value> {
    let s = match value {
        Value::String(s) => s,
        _ => return None,
    };
    let t = s.trim();
    if t.is_empty() || !(t.starts_with('{') || t.starts_with('[')) {
        return None;
    }
    let parsed: Value = serde_json::from_str(t).ok()?;
    if is_plain_object(&parsed) || matches!(parsed, Value::Array(_)) {
        Some(parsed)
    } else {
        None
    }
}

/// `walkObjects(root)` — BFS over nested objects and JSON-encoded
/// strings. Wire inputs are trees (no shared refs/cycles), so identity
/// dedup of objects is unnecessary; string dedup is kept for parity of
/// work done.
fn walk_objects(root: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen_strings: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<Value> = VecDeque::from([root.clone()]);
    while let Some(node) = queue.pop_front() {
        if is_plain_object(&node) {
            out.push(node.clone());
            if let Value::Object(m) = &node {
                for key in NESTED_KEYS {
                    let v = m.get(key);
                    match v {
                        Some(v) if is_plain_object(v) || matches!(v, Value::Array(_)) => {
                            queue.push_back(v.clone());
                        }
                        Some(Value::String(s)) => {
                            if seen_strings.insert(s.clone())
                                && let Some(parsed) = try_parse(&Value::String(s.clone()))
                            {
                                queue.push_back(parsed);
                            }
                        }
                        _ => {}
                    }
                }
            }
        } else if let Value::Array(items) = &node {
            for item in items {
                if is_plain_object(item) || matches!(item, Value::Array(_)) {
                    queue.push_back(item.clone());
                }
            }
        }
    }
    out
}

// ---- public types -------------------------------------------------------------

/// The queue-info object produced by [`parse_qoder_queue_info`] —
/// every field `Option` (JS `undefined` → `None`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct QoderQueueInfo {
    pub code: Option<String>,
    pub sub_code: Option<String>,
    pub is_queued: Option<bool>,
    pub model_key: Option<String>,
    pub queue_type: Option<String>,
    pub queue_count: Option<f64>,
    pub service_available: Option<bool>,
    pub retry_after_seconds: Option<f64>,
    pub wait_time: Option<f64>,
}

impl QoderQueueInfo {
    /// The JS-shaped result object — all nine keys always present;
    /// `None` fields emit `null` (JS emitted `undefined`, which the
    /// typed domain cannot express).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("code".into(), opt_str(&self.code));
        m.insert("subCode".into(), opt_str(&self.sub_code));
        m.insert("isQueued".into(), opt_bool(&self.is_queued));
        m.insert("modelKey".into(), opt_str(&self.model_key));
        m.insert("queueType".into(), opt_str(&self.queue_type));
        m.insert("queueCount".into(), opt_num(&self.queue_count));
        m.insert("serviceAvailable".into(), opt_bool(&self.service_available));
        m.insert(
            "retryAfterSeconds".into(),
            opt_num(&self.retry_after_seconds),
        );
        m.insert("waitTime".into(), opt_num(&self.wait_time));
        Value::Object(m)
    }
}

fn opt_str(v: &Option<String>) -> Value {
    v.as_ref().map_or(Value::Null, |s| Value::String(s.clone()))
}

fn opt_bool(v: &Option<bool>) -> Value {
    v.map_or(Value::Null, Value::Bool)
}

fn opt_num(v: &Option<f64>) -> Value {
    v.map_or(Value::Null, |n| serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number))
}

/// The status object produced by [`parse_qoder_queue_status`].
#[derive(Debug, Clone, PartialEq)]
pub struct QoderQueueStatus {
    pub is_queued: bool,
    pub service_available: Option<bool>,
    pub model_key: Option<String>,
    pub queue_type: Option<String>,
    pub queue_count: Option<f64>,
    pub retry_after_seconds: Option<f64>,
    pub wait_time: Option<f64>,
}

impl QoderQueueStatus {
    /// The JS-shaped result object (`isQueued` always present).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("isQueued".into(), Value::Bool(self.is_queued));
        m.insert("serviceAvailable".into(), opt_bool(&self.service_available));
        m.insert("modelKey".into(), opt_str(&self.model_key));
        m.insert("queueType".into(), opt_str(&self.queue_type));
        m.insert("queueCount".into(), opt_num(&self.queue_count));
        m.insert(
            "retryAfterSeconds".into(),
            opt_num(&self.retry_after_seconds),
        );
        m.insert("waitTime".into(), opt_num(&self.wait_time));
        Value::Object(m)
    }
}

// ---- exports ------------------------------------------------------------------

/// `parseQoderQueueInfo(input)` — `Some(QoderQueueInfo)` when the
/// queued predicate holds, `None` otherwise (JS `null`).
pub fn parse_qoder_queue_info(input: &Value) -> Option<QoderQueueInfo> {
    let root = match input {
        Value::String(_) => try_parse(input),
        _ => Some(input.clone()),
    };
    let root = root.filter(|v| js_truthy(v))?;

    let objects = walk_objects(&root);
    // info slots: first non-undefined value wins.
    let mut code: Option<String> = None;
    let mut sub_code: Option<String> = None;
    let mut is_queued: Option<bool> = None;
    let mut model_key: Option<String> = None;
    let mut queue_type: Option<String> = None;
    let mut queue_count: Option<f64> = None;
    let mut service_available: Option<bool> = None;
    let mut retry_after: Option<f64> = None;
    let mut wait_time: Option<f64> = None;

    for obj in &objects {
        if code.is_none() {
            code = to_js_string(get(obj, "code"));
        }
        if sub_code.is_none() {
            sub_code = to_js_string(get(obj, "subCode"));
        }
        if is_queued.is_none() {
            is_queued = to_bool(get(obj, "isQueued"));
        }
        if model_key.is_none() {
            model_key = to_js_string(get(obj, "modelKey"));
        }
        if queue_type.is_none() {
            queue_type = to_js_string(get(obj, "queueType"));
        }
        if queue_count.is_none() {
            queue_count = to_number(get(obj, "queueCount"));
        }
        if service_available.is_none() {
            service_available = to_bool(get(obj, "serviceAvailable"));
        }
        if retry_after.is_none() {
            retry_after = to_number(get(obj, "retryAfterSeconds"));
        }
        if wait_time.is_none() {
            wait_time = to_number(get(obj, "waitTime"));
        }
    }

    // `info.isQueued === true || info.serviceAvailable === false ||
    //  info.subCode === "RESOURCE_LIMIT" || info.code === "10605"`
    let queued = is_queued == Some(true)
        || service_available == Some(false)
        || sub_code.as_deref() == Some("RESOURCE_LIMIT")
        || code.as_deref() == Some(QODER_QUEUE_CODE);
    if !queued {
        return None;
    }

    Some(QoderQueueInfo {
        code,
        sub_code,
        is_queued,
        model_key,
        queue_type,
        queue_count,
        service_available,
        retry_after_seconds: retry_after,
        wait_time,
    })
}

/// `isQoderQueuedBody(input)` — `parseQoderQueueInfo(input) != null`.
pub fn is_qoder_queued_body(input: &Value) -> bool {
    parse_qoder_queue_info(input).is_some()
}

/// `computeQoderQueueDelayMs(info, { fromStatus })`.
///
/// `info` supplies the `retryAfterSeconds`/`waitTime` hints (already
/// `toNumber`-coerced `Option<f64>` — see [`QoderQueueInfo`]);
/// `from_status` is the destructured `fromStatus` flag.
///
/// `(hint ?? 30_000) * 1000`… precisely: `hint_ms = hint.unwrap_or(30_000)`,
/// floored at 30_000 when `from_status`, clamped to [15_000, 60_000].
pub fn compute_qoder_queue_delay_ms(
    retry_after_seconds: Option<f64>,
    wait_time: Option<f64>,
    from_status: bool,
) -> f64 {
    // `info?.retryAfterSeconds ?? info?.waitTime` through toNumber.
    let hint = retry_after_seconds.or(wait_time);
    let mut ms = match hint {
        Some(h) => h * 1000.0,
        None => DEFAULT_RETRY_MS,
    };
    if from_status {
        ms = ms.max(STATUS_HINT_FLOOR_MS);
    }
    ms.clamp(MIN_RETRY_MS, MAX_RETRY_MS)
}

/// `parseQoderQueueStatus(input)` — `Some(QoderQueueStatus)` when the
/// root object carries a strict-boolean `isQueued`, else `None`.
pub fn parse_qoder_queue_status(input: &Value) -> Option<QoderQueueStatus> {
    let root = match input {
        Value::String(_) => try_parse(input),
        _ => Some(input.clone()),
    };
    let root = root?;
    if !is_plain_object(&root) {
        return None;
    }
    let is_queued = to_bool(get(&root, "isQueued"))?;
    Some(QoderQueueStatus {
        is_queued,
        service_available: to_bool(get(&root, "serviceAvailable")),
        model_key: to_js_string(get(&root, "modelKey")),
        queue_type: to_js_string(get(&root, "queueType")),
        queue_count: to_number(get(&root, "queueCount")),
        retry_after_seconds: to_number(get(&root, "retryAfterSeconds")),
        wait_time: to_number(get(&root, "waitTime")),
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
pub mod wire;
