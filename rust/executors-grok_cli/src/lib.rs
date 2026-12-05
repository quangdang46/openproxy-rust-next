//! Typed Rust port of the pure helpers in `open-sse/executors/grok-cli.js`.
//!
//! Ported surface (the three exports `rust-anything` could record —
//! `cases.jsonl`, 56 cases, all plain JSON, zero wire markers):
//!
//! - [`count_grok_cli_user_turns`] — `countGrokCliUserTurns(input)`
//!   (`grok-cli.js:72`): number of `role === "user"` items in
//!   `input` (an array of Responses-API items), clamped to ≥ 1.
//! - [`normalize_grok_cli_effort`] — `normalizeGrokCliEffort(value)`
//!   (`grok-cli.js:124`): trim + lowercase; `"max"` → `"xhigh"`;
//!   `low|medium|high|xhigh` pass through; anything else → `"high"`.
//! - [`normalize_grok_cli_input`] — `normalizeGrokCliInput(body)`
//!   (`grok-cli.js:209`): rewrites `body.input` in place in JS; here it
//!   takes `&Value` and returns the updated body (see *Divergences*).
//!
//! NOT ported (stay JS-side, `js_only` in `src/port.rs`):
//! `resolveGrokCliTurnIdx`, `_getGrokCliTurnStoreSize`,
//! `resolveGrokCliSessionId`, `_resetGrokCliTurnStore` — module-level
//! `Map`/`WeakMap` turn stores, `Date.now()` and `MEMORY_CONFIG` TTLs
//! cannot cross a pure-JSON boundary.
//!
//! # JS-semantics notes
//!
//! The typed API speaks plain `serde_json::Value`. JS `typeof`,
//! truthiness, `??`, `||`, property reads (incl. the TypeError on
//! `null`/`undefined` bases), `String.prototype.trim` (WhiteSpace +
//! LineTerminator, U+FEFF included) and `JSON.stringify` are
//! reimplemented below. UTF-16 concerns collapse because every string
//! crossing this API is well-formed Unicode: JS trim/compare on UTF-16
//! units is identical to char-wise trim/equality on the BMP whitespace
//! set used here, and `JSON.stringify` escaping is reproduced via
//! `serde_json`'s string printer plus `js_bridge::js::number_to_string`
//! for numbers.
//!
//! # Divergences from the JS original (INTENTIONAL_CHANGE candidates)
//!
//! - **No mutation**: `normalizeGrokCliInput` mutates `body.input` in
//!   JS; the typed API returns a new `Value` and leaves the input
//!   untouched. Callers that relied on the in-place update must use the
//!   return value.
//! - **Wire markers are ordinary objects**: `$undefined`, `$num`,
//!   `$utf16`, `$bigint`, `$date`, `$bytes`, `$buffer`, `$map`, `$set`,
//!   `$object` inputs are treated as plain objects (e.g. `typeof` →
//!   `"object"`, truthy). The recorded corpus contains zero marker
//!   cases, so nothing observable is lost today; marker-bearing inputs
//!   are skipped by `tests/recorded.rs`.
//! - **`js_get` on arrays**: `v["0"]`-style numeric string keys index
//!   arrays, matching `port.rs`; non-numeric keys on arrays yield
//!   absent, as in JS.

// The real API above is `unsafe`-free. The `napi-compat` transition module
// (src/napi.rs) retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value};

// ---------------------------------------------------------------------------
// Scaffold bridge — JS-semantics engine + NAPI bindings, kept ONLY for the
// `napi-compat` transition feature so `index.cjs` keeps working while the
// JS module is retired. Sun_Set: delete this feature, src/{js,utf16,wire,
// port}.rs, src/napi.rs and index.cjs once `js/9router/open-sse/executors/
// grok-cli.js` is gone. See the feature comment in `Cargo.toml`.
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Plain-JSON JS-semantics helpers
// ---------------------------------------------------------------------------

/// JS `typeof` over plain JSON (`typeof null === "object"`; there is no
/// `undefined` value — absence is `Option::None`).
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null | Value::Array(_) | Value::Object(_) => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
    }
}

/// JS truthiness: `null`, `false`, `0`, `-0`, `NaN`, `""` are falsy;
/// objects and arrays are always truthy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn js_truthy_opt(v: Option<&Value>) -> bool {
    // Absent ≈ JS `undefined` → falsy.
    v.is_some_and(js_truthy)
}

/// JS property read `v[key]`; `Ok(None)` = absent (≈ `undefined`).
/// `Err` where JS throws a TypeError (`null` base; there is no `undefined`
/// base in the typed domain). Primitives yield `None`, matching boxed
/// property access (`(1).x === undefined`). Arrays accept canonical
/// numeric-string indices, as in JS.
fn js_get<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if matches!(v, Value::Null) {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    Ok(match v {
        Value::Object(o) => o.get(key),
        Value::Array(a) => key
            .parse::<usize>()
            .ok()
            .and_then(|i| a.get(i)),
        _ => None,
    })
}

/// `v.prop` as an owned `Option` (`None` ≈ `undefined`).
fn prop(v: &Value, key: &str) -> Result<Option<Value>, String> {
    Ok(js_get(v, key)?.cloned())
}

/// `a || b` over optional property reads: `a` when truthy, else `b`
/// (which itself may be absent ≈ `undefined`).
fn or(a: Option<&Value>, b: Option<&Value>) -> Option<Value> {
    match a {
        Some(v) if js_truthy(v) => Some(v.clone()),
        _ => b.cloned(),
    }
}

/// JS `String.prototype.trim`: WhiteSpace + LineTerminator. Every code
/// point in that set is BMP, so char-wise trimming equals the UTF-16-unit
/// trim `port.rs` performs.
fn js_trim(s: &str) -> String {
    fn is_ws(c: char) -> bool {
        matches!(
            c,
            '\u{0009}' | '\u{000a}' | '\u{000b}' | '\u{000c}' | '\u{000d}' | '\u{0020}'
                | '\u{00a0}' | '\u{feff}' | '\u{1680}' | '\u{2028}' | '\u{2029}'
                | '\u{202f}' | '\u{205f}' | '\u{3000}'
        ) || ('\u{2000}'..='\u{200a}').contains(&c)
    }
    s.trim_matches(is_ws).to_string()
}

fn str_is(v: Option<&Value>, s: &str) -> bool {
    matches!(v, Some(Value::String(x)) if x == s)
}

// ---------------------------------------------------------------------------
// JSON.stringify over plain JSON (no markers, no undefined, no BigInt)
// ---------------------------------------------------------------------------

/// JS `JSON.stringify(value)` restricted to plain JSON values.
/// Infallible here: NaN/±Infinity cannot appear in `serde_json::Value`
/// and BigInt does not exist in the typed domain.
fn js_json_stringify(v: &Value) -> String {
    let mut out = String::new();
    write_json(v, &mut out);
    out
}

fn write_json(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            // JSON.stringify: non-finite → null (unreachable for serde_json
            // numbers); -0 → "0". `number_to_string` already prints "0"
            // for -0 and uses JS digit selection otherwise.
            let f = n.as_f64().unwrap_or(f64::NAN);
            if !f.is_finite() {
                out.push_str("null");
            } else {
                out.push_str(&js_bridge::js::number_to_string(f));
            }
        }
        Value::String(s) => {
            // serde_json's string escaping matches JSON.stringify:
            // `\"`, `\\`, the short escapes, `\u00XX` for other C0
            // controls, raw UTF-8 otherwise.
            out.push_str(&serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()));
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, val)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".into()));
                out.push(':');
                write_json(val, out);
            }
            out.push('}');
        }
    }
}

/// `stringifyGrokCliToolOutput`: string → itself; `undefined` (absent)
/// → `""`; else `JSON.stringify(output)`.
fn stringify_tool_output(output: Option<&Value>) -> String {
    match output {
        Some(Value::String(s)) => s.clone(),
        None => String::new(),
        Some(v) => js_json_stringify(v),
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// `countGrokCliUserTurns(input)` — count `role === "user"` items in the
/// Responses-style `input` array, clamped to a minimum of 1. Non-array
/// input returns 1 (the JS original's `!Array.isArray` early return).
pub fn count_grok_cli_user_turns(input: &Value) -> u64 {
    let Value::Array(items) = input else {
        return 1;
    };
    let mut n: u64 = 0;
    for item in items {
        // `!item || typeof item !== "object" || Array.isArray(item)` → skip
        if !js_truthy(item) || js_typeof(item) != "object" || matches!(item, Value::Array(_)) {
            continue;
        }
        // `const type = typeof item.type === "string" ? item.type : ""`;
        // skip unless type is "" or "message" (or not a string at all).
        let t = prop(item, "type").ok().flatten();
        let type_ok = !matches!(t.as_ref(), Some(Value::String(s)) if !s.is_empty() && s != "message");
        if !type_ok {
            continue;
        }
        let role = prop(item, "role").ok().flatten();
        if str_is(role.as_ref(), "user") {
            n += 1;
        }
    }
    n.max(1)
}

/// `normalizeGrokCliEffort(value)` — JS-trim + lowercase; `"max"` maps to
/// `"xhigh"`; `low|medium|high|xhigh` pass through; everything else
/// (including non-strings) becomes `"high"`.
pub fn normalize_grok_cli_effort(value: &Value) -> String {
    let effort = match value {
        Value::String(s) => js_trim(s).to_lowercase(),
        _ => String::new(),
    };
    match effort.as_str() {
        "max" => "xhigh".to_string(),
        "low" | "medium" | "high" | "xhigh" => effort,
        _ => "high".to_string(),
    }
}

/// `normalizeGrokCliSessionId`/`resolveGrokCliTurnIdx`/`_getGrokCliTurnStoreSize`
/// stay JS-side (module state). See the module docs.

/// `normalizeGrokCliInput(body)` — normalizes `body.input` (a Responses
/// API item list) for the Grok CLI upstream: drops opaque
/// `internal_chat_message_metadata_passthrough`, converts
/// `reasoning`/`custom_tool_call*`/`function_call*` items into the
/// `function_call`/`function_call_output` shapes the CLI expects, and
/// filters `function_call_output` items whose `call_id` has no matching
/// `function_call`.
///
/// Returns the updated body. Unlike the JS original this does NOT mutate
/// the input — see *Divergences* in the module docs. Non-object bodies
/// and bodies whose `input` is not an array are returned unchanged
/// (cloned), matching the JS early returns.
pub fn normalize_grok_cli_input(body: &Value) -> Result<Value, String> {
    // `if (!Array.isArray(body?.input)) return body` — `body?.` on
    // null/undefined yields undefined; primitives yield undefined too.
    if body.is_null() || js_typeof(body) != "object" {
        return Ok(body.clone());
    }
    let input = prop(body, "input")?;
    let Some(Value::Array(items)) = input else {
        return Ok(body.clone());
    };

    // `body.input.map(normalizeGrokCliInputItem).filter(Boolean)`
    let mut normalized: Vec<Value> = Vec::new();
    for item in &items {
        let mapped = normalize_input_item(item)?;
        if js_truthy(&mapped) {
            normalized.push(mapped);
        }
    }

    // `callIds = new Set(normalized.filter(fc && call_id).map(call_id))`
    // — SameValueZero over plain JSON: numbers compare by value, strings
    // by content, everything else by identity (distinct objects never
    // match, `null === null` does).
    let mut call_ids: Vec<Value> = Vec::new();
    for item in &normalized {
        let t = prop(item, "type")?;
        if !str_is(t.as_ref(), "function_call") {
            continue;
        }
        let cid = prop(item, "call_id")?;
        if js_truthy_opt(cid.as_ref()) && !call_ids.iter().any(|c| same_value_zero(c, cid.as_ref().unwrap())) {
            call_ids.push(cid.unwrap());
        }
    }

    // `body.input = normalized.filter(item => item?.type !== "function_call_output" || callIds.has(item.call_id))`
    let mut filtered: Vec<Value> = Vec::with_capacity(normalized.len());
    for item in normalized {
        let t = prop(&item, "type")?;
        if !str_is(t.as_ref(), "function_call_output") {
            filtered.push(item);
            continue;
        }
        let cid = prop(&item, "call_id")?;
        if cid
            .as_ref()
            .is_some_and(|c| call_ids.iter().any(|k| same_value_zero(k, c)))
        {
            filtered.push(item);
        }
    }

    // `body.input = filtered` — only reachable when body is a plain
    // object (`input` was an array, so body cannot be an array itself
    // unless it also has an "input" property, impossible for arrays via
    // js_get... actually arrays CAN have props in JS; port.rs guards
    // with `if let Value::Object` — keep that).
    let mut out = body.clone();
    if let Value::Object(o) = &mut out {
        o.insert("input".to_string(), Value::Array(filtered));
    }
    Ok(out)
}

/// JS `Set`/`Map` SameValueZero over plain JSON. Object identity cannot
/// be expressed — two distinct object values never match (matching
/// `port.rs`'s comment); `null` matches `null`.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (js_typeof(a), js_typeof(b)) {
        ("number", "number") => {
            let (x, y) = (
                a.as_f64().unwrap_or(f64::NAN),
                b.as_f64().unwrap_or(f64::NAN),
            );
            x == y || (x.is_nan() && y.is_nan())
        }
        ("string", "string") => a == b,
        ("boolean", "boolean") => a == b,
        ("object", "object") => a.is_null() && b.is_null(),
        _ => false,
    }
}

/// `/^(?:rs|msg|fc)_[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i`
fn is_native_item_id(id: Option<&Value>) -> bool {
    let Some(Value::String(s)) = id else {
        return false;
    };
    let b = s.as_bytes();
    let prefix_len = if b.starts_with(b"rs_") {
        3
    } else if b.starts_with(b"msg_") {
        4
    } else if b.starts_with(b"fc_") {
        3
    } else {
        return false;
    };
    let is_hex = |c: u8| c.is_ascii_hexdigit();
    let groups = [8usize, 4, 4, 4, 12];
    let mut i = prefix_len;
    for (gi, &len) in groups.iter().enumerate() {
        if i + len > b.len() || !b[i..i + len].iter().all(|&c| is_hex(c)) {
            return false;
        }
        i += len;
        if gi < groups.len() - 1 {
            if i >= b.len() || b[i] != b'-' {
                return false;
            }
            i += 1;
        }
    }
    i == b.len()
}

/// `normalizeGrokCliInputItem` — see `normalize_grok_cli_input`.
fn normalize_input_item(item: &Value) -> Result<Value, String> {
    // `if (!item || typeof item !== "object" || Array.isArray(item)) return item`
    if !js_truthy(item) || js_typeof(item) != "object" || matches!(item, Value::Array(_)) {
        return Ok(item.clone());
    }
    // `{ internal_chat_message_metadata_passthrough: _m, ...clean } = item`
    // (item is a plain object here — markers are ordinary objects).
    let clean = match item {
        Value::Object(o) => {
            let mut m = Map::new();
            for (k, v) in o {
                if k != "internal_chat_message_metadata_passthrough" {
                    m.insert(k.clone(), v.clone());
                }
            }
            let mut v = Value::Object(m);
            // Re-wrap a spread result that itself looks like a wire
            // marker so downstream revive keeps it a plain object —
            // pure JSON manipulation, kept for output parity.
            if let Value::Object(om) = &v {
                if om.len() == 1
                    && om.keys().next().is_some_and(|k| {
                        matches!(
                            k.as_str(),
                            "$utf16" | "$num" | "$bigint" | "$date" | "$bytes" | "$buffer"
                                | "$map" | "$set" | "$undefined"
                        )
                    })
                {
                    v = serde_json::json!({ "$object": v });
                }
            }
            v
        }
        other => other.clone(),
    };

    let item_type = prop(item, "type")?;
    let item_type_ref = item_type.as_ref();

    if str_is(item_type_ref, "reasoning") {
        let id = prop(item, "id")?;
        let enc = prop(item, "encrypted_content")?;
        // keep only native `rs_|msg_|fc_` ids with string encrypted_content
        if !(is_native_item_id(id.as_ref()) && matches!(enc, Some(Value::String(_)))) {
            return Ok(Value::Null);
        }
        return Ok(clean);
    }

    if str_is(item_type_ref, "custom_tool_call") {
        let call_id = or(prop(item, "call_id")?.as_ref(), prop(item, "id")?.as_ref());
        let name_v = prop(item, "name")?;
        // `typeof item.name === "string" ? item.name.trim() : undefined`
        let name = match name_v {
            Some(Value::String(s)) => Some(js_trim(&s)),
            _ => None,
        };
        if !js_truthy_opt(call_id.as_ref()) || !name.as_ref().is_some_and(|s| !s.is_empty()) {
            return Ok(Value::Null);
        }
        // `arguments: JSON.stringify({ input: stringifyGrokCliToolOutput(item.input ?? item.arguments) })`
        // `??`: input wins unless absent or null; then arguments (which
        // itself may be absent ≈ undefined → "").
        let input_v = prop(item, "input")?;
        let args_v = prop(item, "arguments")?;
        let chosen: Option<&Value> = match input_v.as_ref() {
            Some(v) if !v.is_null() => Some(v),
            _ => args_v.as_ref(),
        };
        let out_str = stringify_tool_output(chosen);
        let mut args_obj = Map::new();
        args_obj.insert("input".to_string(), Value::String(out_str));
        let arguments = js_json_stringify(&Value::Object(args_obj));
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call".into()));
        o.insert("call_id".into(), call_id.unwrap());
        o.insert("name".into(), Value::String(name.unwrap()));
        o.insert("arguments".into(), Value::String(arguments));
        return Ok(Value::Object(o));
    }

    if str_is(item_type_ref, "custom_tool_call_output") || str_is(item_type_ref, "function_call_output") {
        let call_id = or(prop(item, "call_id")?.as_ref(), prop(item, "id")?.as_ref());
        if !js_truthy_opt(call_id.as_ref()) {
            return Ok(Value::Null);
        }
        let output = prop(item, "output")?;
        let out_str = stringify_tool_output(output.as_ref());
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call_output".into()));
        o.insert("call_id".into(), call_id.unwrap());
        o.insert("output".into(), Value::String(out_str));
        return Ok(Value::Object(o));
    }

    if str_is(item_type_ref, "function_call") {
        let call_id = or(prop(item, "call_id")?.as_ref(), prop(item, "id")?.as_ref());
        let name_v = prop(item, "name")?;
        let name = match name_v {
            Some(Value::String(s)) => Some(js_trim(&s)),
            _ => None,
        };
        if !js_truthy_opt(call_id.as_ref()) || !name.as_ref().is_some_and(|s| !s.is_empty()) {
            return Ok(Value::Null);
        }
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call".into()));
        let id_v = prop(item, "id")?;
        if is_native_item_id(id_v.as_ref()) {
            o.insert("id".into(), id_v.unwrap());
        }
        o.insert("call_id".into(), call_id.unwrap());
        o.insert("name".into(), Value::String(name.unwrap()));
        // `arguments`: string → verbatim; else `JSON.stringify(arguments ?? {})`
        let args_v = prop(item, "arguments")?;
        let arguments = match args_v {
            Some(Value::String(s)) => Value::String(s),
            other => {
                // `item.arguments ?? {}` — absent or null → {}
                let v = match other {
                    Some(v) if !v.is_null() => v,
                    _ => Value::Object(Map::new()),
                };
                Value::String(js_json_stringify(&v))
            }
        };
        o.insert("arguments".into(), arguments);
        let status_v = prop(item, "status")?;
        if let Some(Value::String(s)) = status_v {
            o.insert("status".into(), Value::String(s));
        }
        return Ok(Value::Object(o));
    }

    Ok(clean)
}
