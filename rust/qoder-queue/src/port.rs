//! The Rust port of `open-sse/shared/qoder/queue.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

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

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn undef() -> Value {
    js_bridge::js::undefined()
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !is_undef(v),
    }
}

/// `v !== null && typeof v === "object" && !Array.isArray(v)` — the
/// `{$undefined}` marker is `undefined` in JS, not an object.
fn is_plain_object(v: &Value) -> bool {
    matches!(v, Value::Object(_)) && !is_undef(v)
}

/// `obj[key]` member access.
fn get<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `toNumber(v)` — finite number or numeric string, else undefined.
fn to_number(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    if is_undef(v) {
        return None;
    }
    match v {
        Value::Number(_) => {
            let n = js_bridge::js::as_number(v)?;
            if n.is_finite() { Some(n) } else { None }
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

/// `toString(v)` — non-blank string trimmed, else undefined.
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

/// `toBool(v)` — strict booleans and exact "true"/"false" strings.
fn to_bool(v: Option<&Value>) -> Option<bool> {
    match v {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) if s == "true" => Some(true),
        Some(Value::String(s)) if s == "false" => Some(false),
        _ => None,
    }
}

/// `tryParse(value)` — JSON.parse of strings starting with { or [ that yield
/// an object or array.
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

/// `walkObjects(root)` — BFS over nested objects and JSON-encoded strings.
/// Wire inputs are trees (no shared refs/cycles), so identity dedup of
/// objects is unnecessary; string dedup is kept for parity of work done.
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

fn info_field(out: &mut Map<String, Value>, key: &str, v: Option<Value>) {
    out.insert(key.to_string(), v.unwrap_or_else(undef));
}

/// Port of `parseQoderQueueInfo` (`open-sse/shared/qoder/queue.js:118`).
pub fn parse_qoder_queue_info(input: Value) -> Result<Value, String> {
    let root = match &input {
        Value::String(_) => try_parse(&input),
        _ => Some(input.clone()),
    };
    let Some(root) = root.filter(js_truthy) else {
        return Ok(Value::Null);
    };

    let objects = walk_objects(&root);
    // info slots: undefined until first non-undefined value wins.
    let mut code: Option<Value> = None;
    let mut sub_code: Option<Value> = None;
    let mut is_queued: Option<Value> = None;
    let mut model_key: Option<Value> = None;
    let mut queue_type: Option<Value> = None;
    let mut queue_count: Option<Value> = None;
    let mut service_available: Option<Value> = None;
    let mut retry_after: Option<Value> = None;
    let mut wait_time: Option<Value> = None;

    for obj in &objects {
        if code.is_none() {
            code = to_js_string(get(obj, "code")).map(Value::String);
        }
        if sub_code.is_none() {
            sub_code = to_js_string(get(obj, "subCode")).map(Value::String);
        }
        if is_queued.is_none() {
            is_queued = to_bool(get(obj, "isQueued")).map(Value::Bool);
        }
        if model_key.is_none() {
            model_key = to_js_string(get(obj, "modelKey")).map(Value::String);
        }
        if queue_type.is_none() {
            queue_type = to_js_string(get(obj, "queueType")).map(Value::String);
        }
        if queue_count.is_none() {
            queue_count = to_number(get(obj, "queueCount")).map(js_bridge::js::number);
        }
        if service_available.is_none() {
            service_available = to_bool(get(obj, "serviceAvailable")).map(Value::Bool);
        }
        if retry_after.is_none() {
            retry_after = to_number(get(obj, "retryAfterSeconds")).map(js_bridge::js::number);
        }
        if wait_time.is_none() {
            wait_time = to_number(get(obj, "waitTime")).map(js_bridge::js::number);
        }
    }

    // `info.isQueued === true || info.serviceAvailable === false ||
    //  info.subCode === "RESOURCE_LIMIT" || info.code === "10605"`
    let queued = is_queued.as_ref() == Some(&Value::Bool(true))
        || service_available.as_ref() == Some(&Value::Bool(false))
        || sub_code.as_ref().and_then(|v| v.as_str()) == Some("RESOURCE_LIMIT")
        || code.as_ref().and_then(|v| v.as_str()) == Some(QODER_QUEUE_CODE);
    if !queued {
        return Ok(Value::Null);
    }

    let mut out = Map::new();
    info_field(&mut out, "code", code);
    info_field(&mut out, "subCode", sub_code);
    info_field(&mut out, "isQueued", is_queued);
    info_field(&mut out, "modelKey", model_key);
    info_field(&mut out, "queueType", queue_type);
    info_field(&mut out, "queueCount", queue_count);
    info_field(&mut out, "serviceAvailable", service_available);
    info_field(&mut out, "retryAfterSeconds", retry_after);
    info_field(&mut out, "waitTime", wait_time);
    Ok(Value::Object(out))
}

/// Port of `isQoderQueuedBody` (`open-sse/shared/qoder/queue.js:161`).
pub fn is_qoder_queued_body(input: Value) -> Result<Value, String> {
    let info = parse_qoder_queue_info(input)?;
    Ok(Value::Bool(!info.is_null()))
}

/// Port of `computeQoderQueueDelayMs` (`open-sse/shared/qoder/queue.js:179`).
pub fn compute_qoder_queue_delay_ms(info: Value, arg1: Value) -> Result<Value, String> {
    // `{ fromStatus = false } = {}` — undefined → {}, null → TypeError,
    // primitives destructure to undefined props.
    let options = if is_undef(&arg1) {
        Value::Object(Map::new())
    } else {
        arg1
    };
    if options.is_null() {
        return Err(
            "Cannot destructure property 'fromStatus' of 'null' as it is null.".to_string(),
        );
    }
    let from_status = get(&options, "fromStatus").is_some_and(js_truthy);
    // `info?.retryAfterSeconds ?? info?.waitTime` passed through toNumber each.
    let hint =
        to_number(get(&info, "retryAfterSeconds")).or_else(|| to_number(get(&info, "waitTime")));
    let mut ms = match hint {
        Some(h) => h * 1000.0,
        None => DEFAULT_RETRY_MS,
    };
    if from_status {
        ms = ms.max(STATUS_HINT_FLOOR_MS);
    }
    let out = ms.clamp(MIN_RETRY_MS, MAX_RETRY_MS);
    Ok(js_bridge::js::number(out))
}

/// Port of `parseQoderQueueStatus` (`open-sse/shared/qoder/queue.js:210`).
pub fn parse_qoder_queue_status(input: Value) -> Result<Value, String> {
    let root = match &input {
        Value::String(_) => try_parse(&input),
        _ => Some(input.clone()),
    };
    let Some(root) = root else {
        return Ok(Value::Null);
    };
    if !is_plain_object(&root) {
        return Ok(Value::Null);
    }
    let is_queued = to_bool(get(&root, "isQueued"));
    let Some(is_queued) = is_queued else {
        return Ok(Value::Null);
    };
    let mut out = Map::new();
    out.insert("isQueued".into(), Value::Bool(is_queued));
    info_field(
        &mut out,
        "serviceAvailable",
        to_bool(get(&root, "serviceAvailable")).map(Value::Bool),
    );
    info_field(
        &mut out,
        "modelKey",
        to_js_string(get(&root, "modelKey")).map(Value::String),
    );
    info_field(
        &mut out,
        "queueType",
        to_js_string(get(&root, "queueType")).map(Value::String),
    );
    info_field(
        &mut out,
        "queueCount",
        to_number(get(&root, "queueCount")).map(js_bridge::js::number),
    );
    info_field(
        &mut out,
        "retryAfterSeconds",
        to_number(get(&root, "retryAfterSeconds")).map(js_bridge::js::number),
    );
    info_field(
        &mut out,
        "waitTime",
        to_number(get(&root, "waitTime")).map(js_bridge::js::number),
    );
    Ok(Value::Object(out))
}
