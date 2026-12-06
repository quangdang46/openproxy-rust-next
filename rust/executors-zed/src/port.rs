//! The Rust port of `rust/executors-zed-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

use js_bridge::js;
// ─── normalizeZedProvider ────────────────────────────────────────────────────

/// Port of `normalizeZedProvider` (`oracle.mjs`).
pub fn normalize_zed_provider(value: Value, model: Value) -> Result<Value, String> {
    // `String(value || "").toLowerCase()`
    let raw = lowered_string(&value);
    let provider = if raw == "anthropic" {
        "anthropic"
    } else if raw == "openai" || raw == "open_ai" {
        "open_ai"
    } else if raw == "google" || raw == "gemini" {
        "google"
    } else if raw == "xai" || raw == "x_ai" || raw == "x-ai" {
        "x_ai"
    } else {
        let m = lowered_string(&model);
        if m.contains("claude") {
            "anthropic"
        } else if m.contains("gemini") {
            "google"
        } else if m.contains("grok") || m.contains("xai") {
            "x_ai"
        } else {
            "open_ai"
        }
    };
    Ok(json!(provider))
}

/// `String(v || "").toLowerCase()`.
fn lowered_string(v: &Value) -> String {
    let s = if js::js_truthy(v) {
        js::js_to_string(v)
    } else {
        String::new()
    };
    s.to_lowercase()
}

// ─── unwrapZedLine ───────────────────────────────────────────────────────────

/// Port of `unwrapZedLine` (`oracle.mjs`).
pub fn unwrap_zed_line(line: Value) -> Result<Value, String> {
    if matches!(line, Value::Null) {
        return Err("Cannot read properties of null (reading 'replace')".into());
    }
    if js::is_undef(&line) {
        return Err("Cannot read properties of undefined (reading 'replace')".into());
    }
    if !js::js_is_string(&line) {
        return Err("line.replace is not a function".into());
    }
    let mut text = js::string_text(&line).unwrap_or_default();
    // `line.replace(/\r$/, "")` — one trailing CR.
    if text.ends_with('\r') {
        text.pop();
    }
    // `.trim()`
    let trimmed = js::js_trim(&text).to_string();
    if trimmed.is_empty() {
        return Ok(Value::Null);
    }
    let mut text = trimmed;
    if text.starts_with("data:") {
        // `text.slice(5).trimStart()` — leading whitespace only.
        let rest = &text[5..];
        text = rest
            .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
            .to_string();
    }
    if text == "[DONE]" {
        let mut out = Map::new();
        out.insert("done".to_string(), json!(true));
        return Ok(Value::Object(out));
    }
    let parsed = match serde_json::from_str::<Value>(&text) {
        Ok(p) => p,
        Err(_) => return Ok(Value::Null),
    };
    let mut out = Map::new();
    if js::js_truthy(&parsed) {
        if let Value::Object(o) = &parsed {
            if o.contains_key("event") {
                out.insert(
                    "event".to_string(),
                    o.get("event").cloned().unwrap_or(Value::Null),
                );
                return Ok(Value::Object(out));
            }
            if o.contains_key("status") {
                out.insert(
                    "status".to_string(),
                    o.get("status").cloned().unwrap_or(Value::Null),
                );
                return Ok(Value::Object(out));
            }
        }
    }
    out.insert("event".to_string(), parsed);
    Ok(Value::Object(out))
}

// ─── normalizeStatus ─────────────────────────────────────────────────────────

/// `Object.keys(v)` first key in JS order: canonical array-index keys
/// ascending, then insertion order.
fn first_key_js_order(map: &Map<String, Value>) -> Option<&String> {
    let mut best_index: Option<(u64, &String)> = None;
    let mut first_rest: Option<&String> = None;
    for k in map.keys() {
        match js::is_array_index_key(k) {
            Some(n) => {
                if best_index.is_none_or(|(bn, _)| n < bn) {
                    best_index = Some((n, k));
                }
            }
            None => {
                if first_rest.is_none() {
                    first_rest = Some(k);
                }
            }
        }
    }
    best_index.map(|(_, k)| k).or(first_rest)
}

/// Single-key transport marker name, if `v` is one.
fn marker_kind(v: &Value) -> Option<&str> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    [
        "$undefined",
        "$utf16",
        "$num",
        "$bigint",
        "$date",
        "$map",
        "$set",
        "$bytes",
        "$buffer",
    ]
    .iter()
    .find(|k| o.contains_key(**k))
    .copied()
}

/// `typeof v === "object"` for values that may carry transport markers:
/// Map/Set/Date/typed-array markers are objects; undefined/number/bigint/
/// string markers are not.
fn is_js_object_type(v: &Value) -> bool {
    match marker_kind(v) {
        Some("$map") | Some("$set") | Some("$date") | Some("$bytes") | Some("$buffer") => true,
        Some(_) => false,
        None => matches!(v, Value::Object(_) | Value::Array(_)),
    }
}

/// Entries of a spreadable JS value in `Object.keys` order: plain objects use
/// JS key order; arrays yield `"0".."n-1"`; Map/Set/Date markers yield none;
/// typed-array markers yield byte indices; `null`/`undefined` yield none.
fn spread_entries(v: &Value) -> Vec<(String, Value)> {
    match marker_kind(v) {
        Some("$map") | Some("$set") | Some("$date") => return Vec::new(),
        Some("$bytes") | Some("$buffer") => {
            if let Some(items) = v
                .as_object()
                .and_then(|o| o.values().next())
                .and_then(|x| x.as_array())
            {
                return items
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (i.to_string(), b.clone()))
                    .collect();
            }
            return Vec::new();
        }
        Some(_) => return Vec::new(),
        None => {}
    }
    match v {
        Value::Object(o) if !js::is_undef(v) => {
            // Marker objects for non-plain JS types have no spreadable keys
            // in the recorded domain ($map/$set/$date → {}, typed arrays →
            // indices — handled by callers before reaching here).
            let mut indexed: Vec<(u64, String, Value)> = Vec::new();
            let mut rest: Vec<(String, Value)> = Vec::new();
            for (k, val) in o {
                match js::is_array_index_key(k) {
                    Some(n) => indexed.push((n, k.clone(), val.clone())),
                    None => rest.push((k.clone(), val.clone())),
                }
            }
            indexed.sort_by_key(|(n, _, _)| *n);
            indexed
                .into_iter()
                .map(|(_, k, v)| (k, v))
                .chain(rest)
                .collect()
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        _ => Vec::new(),
    }
}

/// Port of `normalizeStatus` (`oracle.mjs`).
pub fn normalize_status(status: Value) -> Result<Value, String> {
    if !js::js_truthy(&status) {
        return Ok(Value::Null);
    }
    // Transport markers for non-plain JS types.
    if let Value::Object(o) = &status {
        if o.len() == 1 {
            if o.contains_key("$num") || o.contains_key("$bigint") {
                // number / bigint → falls through both typeof checks → null.
                return Ok(Value::Null);
            }
            if o.contains_key("$map")
                || o.contains_key("$set")
                || o.contains_key("$date")
                || o.contains_key("$bytes")
                || o.contains_key("$buffer")
            {
                // Map/Set/Date: `Object.keys` is `[]` → `return status`.
                // Typed arrays: index keys hold numbers → `return status`.
                return Ok(status.clone());
            }
        }
    }
    if js::js_is_string(&status) {
        let mut out = Map::new();
        out.insert("type".to_string(), status.clone());
        return Ok(Value::Object(out));
    }
    if js::js_truthy(&status) && matches!(status, Value::Object(_) | Value::Array(_)) {
        // `typeof status === "object"` — arrays included.
        let keys_owner: Option<Map<String, Value>> = match &status {
            Value::Object(o) => Some(o.clone()),
            Value::Array(items) => {
                let mut m = Map::new();
                for (i, v) in items.iter().enumerate() {
                    m.insert(i.to_string(), v.clone());
                }
                Some(m)
            }
            _ => None,
        };
        let owner = keys_owner.unwrap_or_default();
        let first = first_key_js_order(&owner).cloned();
        if let Some(key) = first {
            if !key.is_empty() {
                if let Some(val) = owner.get(&key) {
                    // `typeof status[key] === "object"` — null counts,
                    // marker objects map to their JS typeof.
                    let is_object = is_js_object_type(val) || matches!(val, Value::Null);
                    if is_object {
                        let mut out = Map::new();
                        out.insert("type".to_string(), json!(key));
                        // `{ type: key, ...status[key] }` — spread may
                        // override `type` (value updated, position kept).
                        for (k, v) in spread_entries(val) {
                            out.insert(k, v);
                        }
                        return Ok(Value::Object(out));
                    }
                }
            }
        }
        return Ok(status.clone());
    }
    Ok(Value::Null)
}
