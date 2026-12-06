//! The Rust port of `open-sse/executors/grok-cli.js`.
//!
//! Ported exports: `countGrokCliUserTurns`, `normalizeGrokCliEffort`,
//! `normalizeGrokCliInput`. The session/turn-store functions
//! (`resolveGrokCliTurnIdx`, `_getGrokCliTurnStoreSize`,
//! `resolveGrokCliSessionId`, `_resetGrokCliTurnStore`) stay JS-side
//! (`js_only`): module-level `Map`/`WeakMap` state, `Date.now()` and
//! `MEMORY_CONFIG` TTLs cannot cross the JSON wire.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// ---------------------------------------------------------------------------
// JS value semantics helpers (JSON + the marker objects `index.cjs` encodes)
// ---------------------------------------------------------------------------

fn is_marker(v: &Value, key: &str) -> bool {
    matches!(v, Value::Object(o) if o.len() == 1 && o.contains_key(key))
}

/// JS `typeof` (markers included; `typeof null === "object"`).
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(o) => {
            if o.len() == 1 {
                if o.contains_key("$undefined") {
                    return "undefined";
                }
                if o.contains_key("$utf16") {
                    return "string";
                }
                if o.contains_key("$num") {
                    return "number";
                }
                if o.contains_key("$bigint") {
                    return "bigint";
                }
            }
            "object"
        }
    }
}

/// Whether `v` is JS `undefined` (the `$undefined` marker).
fn is_undef(v: &Value) -> bool {
    is_marker(v, "$undefined")
}

/// Whether `v` is JS `null` or `undefined`.
fn is_nullish(v: &Value) -> bool {
    matches!(v, Value::Null) || is_undef(v)
}

fn js_num_marker(v: &Value) -> f64 {
    match v.get("$num").and_then(|n| n.as_str()) {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        Some("-0") => -0.0,
        _ => f64::NAN,
    }
}

fn js_num_value(v: &Value) -> f64 {
    if is_marker(v, "$num") {
        js_num_marker(v)
    } else {
        js_bridge::js::as_number(v).unwrap_or(f64::NAN)
    }
}

/// JS truthiness.
fn js_truthy(v: &Value) -> bool {
    match js_typeof(v) {
        "undefined" => false,
        "object" => !matches!(v, Value::Null),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => {
            let n = js_num_value(v);
            n != 0.0 && !n.is_nan()
        }
        "bigint" => !matches!(v.get("$bigint"), Some(Value::String(s)) if s == "0"),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => true,
    }
}

/// `a || b` (owned).
fn js_or(a: &Value, b: &Value) -> Value {
    if js_truthy(a) { a.clone() } else { b.clone() }
}

/// `a ?? b` (owned).
fn js_qq(a: &Value, b: &Value) -> Value {
    if is_nullish(a) { b.clone() } else { a.clone() }
}

/// JS property read `v[key]`; `Ok(None)` = absent. `Err` where JS throws
/// (null/undefined base — primitives yield `None`). `$object` markers are
/// transparent: they encode a plain object that happens to look like a
/// marker, and JS sees the inner object.
fn js_get<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if is_marker(v, "$object")
        && let Some(inner) = v.get("$object")
    {
        return js_get(inner, key);
    }
    if is_undef(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    if matches!(v, Value::Null) {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    Ok(match v {
        Value::Object(o) => o.get(key),
        Value::Array(a) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
        _ => None,
    })
}

/// `v.prop ?? undefined` (owned).
fn js_prop(v: &Value, key: &str) -> Result<Value, String> {
    Ok(js_get(v, key)?
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined))
}

/// JS trim whitespace (WhiteSpace + LineTerminator) on UTF-16 units.
fn js_trim_units(units: &[u16]) -> Vec<u16> {
    let is_ws = |u: u16| {
        matches!(
            u,
            0x0009 | 0x000a | 0x000b | 0x000c | 0x000d | 0x0020 | 0x00a0 | 0xfeff
        ) || (0x2000..=0x200a).contains(&u)
            || matches!(u, 0x1680 | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000)
    };
    let mut s = 0;
    let mut e = units.len();
    while s < e && is_ws(units[s]) {
        s += 1;
    }
    while e > s && is_ws(units[e - 1]) {
        e -= 1;
    }
    units[s..e].to_vec()
}

fn units_eq_str(units: &[u16], s: &str) -> bool {
    units == s.encode_utf16().collect::<Vec<u16>>().as_slice()
}

fn str_is(v: &Value, s: &str) -> bool {
    js_typeof(v) == "string" && units_eq_str(&js_bridge::js::string_units(v).unwrap_or_default(), s)
}

/// JS `JSON.stringify(value)` for JSON+marker values → the JSON text.
fn js_json_stringify(v: &Value) -> Result<String, String> {
    let mut out = String::new();
    js_json_write(v, &mut out)?;
    Ok(out)
}

fn js_json_write(v: &Value, out: &mut String) -> Result<(), String> {
    if is_undef(v) {
        out.push_str("null"); // inside structures undefined → null
        return Ok(());
    }
    match js_typeof(v) {
        "undefined" => {
            out.push_str("null");
            Ok(())
        }
        "object" => {
            if matches!(v, Value::Null) {
                out.push_str("null");
                return Ok(());
            }
            if is_marker(v, "$bigint") {
                return Err("TypeError: Do not know how to serialize a BigInt".into());
            }
            if is_marker(v, "$date") {
                match v.get("$date").and_then(|d| d.as_str()) {
                    Some("Invalid") | None => out.push_str("null"),
                    Some(iso) => js_json_quote_str(iso, out),
                }
                return Ok(());
            }
            if is_marker(v, "$num") {
                match v.get("$num").and_then(|n| n.as_str()) {
                    Some("NaN") | Some("Infinity") | Some("-Infinity") => out.push_str("null"),
                    Some("-0") => out.push('0'),
                    _ => out.push_str("null"),
                }
                return Ok(());
            }
            if is_marker(v, "$bytes") || is_marker(v, "$buffer") {
                let is_buffer = is_marker(v, "$buffer");
                let key = if is_buffer { "$buffer" } else { "$bytes" };
                let bytes = v.get(key).cloned().unwrap_or(Value::Null);
                if is_buffer {
                    // Buffer.prototype.toJSON → {"type":"Buffer","data":[...]}
                    out.push_str("{\"type\":\"Buffer\",\"data\":");
                    js_json_write(&bytes, out)?;
                    out.push('}');
                } else {
                    // Uint8Array → {"0":b,...}
                    out.push('{');
                    if let Value::Array(items) = &bytes {
                        for (i, b) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            out.push_str(&format!("\"{i}\":"));
                            js_json_write(b, out)?;
                        }
                    }
                    out.push('}');
                }
                return Ok(());
            }
            if is_marker(v, "$map") || is_marker(v, "$set") {
                out.push_str("{}");
                return Ok(());
            }
            if is_marker(v, "$object")
                && let Some(inner) = v.get("$object")
            {
                return js_json_write(inner, out);
            }
            if let Value::Array(items) = v {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    js_json_write(item, out)?;
                }
                out.push(']');
                return Ok(());
            }
            out.push('{');
            let mut first = true;
            if let Value::Object(o) = v {
                for (k, val) in o {
                    if is_undef(val) {
                        continue; // undefined object properties are omitted
                    }
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    js_json_quote_str(k, out);
                    out.push(':');
                    js_json_write(val, out)?;
                }
            }
            out.push('}');
            Ok(())
        }
        "boolean" => {
            out.push_str(if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            });
            Ok(())
        }
        "number" => {
            let n = js_num_value(v);
            if n.is_nan() || n.is_infinite() {
                out.push_str("null");
            } else if n == 0.0 {
                out.push('0'); // JSON.stringify(-0) === "0"
            } else {
                out.push_str(&js_bridge::js::number_to_string(n));
            }
            Ok(())
        }
        "bigint" => Err("TypeError: Do not know how to serialize a BigInt".into()),
        "string" => {
            let units = js_bridge::js::string_units(v).unwrap_or_default();
            js_json_quote_units(&units, out);
            Ok(())
        }
        _ => Ok(()),
    }
}

fn js_json_quote_str(s: &str, out: &mut String) {
    js_json_quote_units(&s.encode_utf16().collect::<Vec<u16>>(), out);
}

/// JSON string literal escaping per `JSON.stringify`: control chars and
/// lone surrogates as `\uXXXX`, valid surrogate pairs emitted as the char.
fn js_json_quote_units(units: &[u16], out: &mut String) {
    out.push('"');
    let mut i = 0;
    while i < units.len() {
        let u = units[i];
        match u {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x08 => out.push_str("\\b"),
            0x0c => out.push_str("\\f"),
            0x0a => out.push_str("\\n"),
            0x0d => out.push_str("\\r"),
            0x09 => out.push_str("\\t"),
            0x00..=0x1f => out.push_str(&format!("\\u{:04x}", u)),
            0xd800..=0xdbff => {
                if i + 1 < units.len() && (0xdc00..=0xdfff).contains(&units[i + 1]) {
                    let cp =
                        0x10000 + (((u as u32) - 0xd800) << 10) + ((units[i + 1] as u32) - 0xdc00);
                    if let Some(c) = char::from_u32(cp) {
                        out.push(c);
                    }
                    i += 1;
                } else {
                    out.push_str(&format!("\\u{:04x}", u));
                }
            }
            0xdc00..=0xdfff => out.push_str(&format!("\\u{:04x}", u)),
            _ => {
                if let Some(c) = char::from_u32(u as u32) {
                    out.push(c);
                }
            }
        }
        i += 1;
    }
    out.push('"');
}

// ---------------------------------------------------------------------------
// Ports
// ---------------------------------------------------------------------------

/// Port of `countGrokCliUserTurns` (`open-sse/executors/grok-cli.js:72`).
pub fn count_grok_cli_user_turns(input: serde_json::Value) -> Result<serde_json::Value, String> {
    // if (!Array.isArray(input)) return 1
    let Value::Array(items) = &input else {
        return Ok(Value::from(1));
    };
    let mut n = 0i64;
    for item in items {
        // if (!item || typeof item !== "object" || Array.isArray(item)) continue
        if !js_truthy(item) || js_typeof(item) != "object" || matches!(item, Value::Array(_)) {
            continue;
        }
        // const type = typeof item.type === "string" ? item.type : ""
        let item_type = js_prop(item, "type")?;
        let type_ok = js_typeof(&item_type) != "string"
            || js_bridge::js::string_units(&item_type)
                .is_some_and(|u| u.is_empty() || units_eq_str(&u, "message"));
        if !type_ok {
            continue;
        }
        let role = js_prop(item, "role")?;
        if str_is(&role, "user") {
            n += 1;
        }
    }
    Ok(Value::from(n.max(1)))
}

/// Port of `normalizeGrokCliEffort` (`open-sse/executors/grok-cli.js:124`).
pub fn normalize_grok_cli_effort(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let effort = if js_typeof(&value) == "string" {
        let units = js_bridge::js::string_units(&value).unwrap_or_default();
        let trimmed = js_trim_units(&units);
        String::from_utf16_lossy(&trimmed).to_lowercase()
    } else {
        String::new()
    };
    let out = if effort == "max" {
        "xhigh"
    } else if matches!(effort.as_str(), "low" | "medium" | "high" | "xhigh") {
        effort.as_str()
    } else {
        "high"
    };
    Ok(Value::String(out.to_string()))
}

/// Port of `resolveGrokCliTurnIdx` (`open-sse/executors/grok-cli.js:89`).
pub fn resolve_grok_cli_turn_idx(
    session_id: serde_json::Value,
    input: serde_json::Value,
    request_key: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&session_id, &input, &request_key);
    Err("js_only: resolveGrokCliTurnIdx — module sessionTurnStore Map + requestTurnStore WeakMap + Date.now + MEMORY_CONFIG TTL; stays JS".into())
}

/// Port of `_getGrokCliTurnStoreSize` (`open-sse/executors/grok-cli.js:120`).
pub fn _get_grok_cli_turn_store_size() -> Result<serde_json::Value, String> {
    Err(
        "js_only: _getGrokCliTurnStoreSize — reads the module sessionTurnStore Map size; stays JS"
            .into(),
    )
}

/// Port of `resolveGrokCliSessionId` (`open-sse/executors/grok-cli.js:133`).
pub fn resolve_grok_cli_session_id(
    credentials: serde_json::Value,
    body: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&credentials, &body);
    Err("js_only: resolveGrokCliSessionId — delegates to utils/sessionManager resolveSessionId (header/body heuristics + module state); stays JS".into())
}

/// Port of `normalizeGrokCliInput` (`open-sse/executors/grok-cli.js:209`).
///
/// The original changes `body` in place: this port takes it by `&mut` and must leave it as the original does. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn normalize_grok_cli_input(body: &mut serde_json::Value) -> Result<serde_json::Value, String> {
    // if (!Array.isArray(body?.input)) return body — `body?.` on null/undefined
    // yields undefined; primitives yield undefined too.
    if is_nullish(body) || js_typeof(body) != "object" {
        return Ok(body.clone());
    }
    let input_v = js_get(body, "input")?.cloned();
    let Some(Value::Array(items)) = input_v else {
        return Ok(body.clone());
    };

    // body.input.map(normalizeGrokCliInputItem).filter(Boolean)
    let mut normalized: Vec<Value> = Vec::new();
    for item in &items {
        let mapped = normalize_grok_cli_input_item(item)?;
        if js_truthy(&mapped) {
            normalized.push(mapped);
        }
    }

    // callIds = new Set(normalized.filter(fc && call_id).map(call_id))
    let mut call_ids: Vec<Value> = Vec::new();
    for item in &normalized {
        if str_is(&js_prop(item, "type")?, "function_call") {
            let cid = js_prop(item, "call_id")?;
            if js_truthy(&cid) && !call_ids.iter().any(|c| js_same_value_zero(c, &cid)) {
                call_ids.push(cid);
            }
        }
    }

    // body.input = normalized.filter(item => item?.type !== "function_call_output" || callIds.has(item.call_id))
    let filtered: Vec<Value> = normalized
        .into_iter()
        .filter(|item| {
            let is_fco = js_prop(item, "type").is_ok_and(|t| str_is(&t, "function_call_output"));
            if !is_fco {
                return true;
            }
            js_prop(item, "call_id")
                .is_ok_and(|c| call_ids.iter().any(|k| js_same_value_zero(k, &c)))
        })
        .collect();

    if let Value::Object(o) = body {
        o.insert("input".to_string(), Value::Array(filtered));
    }
    Ok(body.clone())
}

/// JS `Set` membership (SameValueZero). Objects compare by reference — over
/// the JSON wire each object is distinct, so object pairs never match.
fn js_same_value_zero(a: &Value, b: &Value) -> bool {
    match (js_typeof(a), js_typeof(b)) {
        ("number", "number") => {
            let (x, y) = (js_num_value(a), js_num_value(b));
            x == y || (x.is_nan() && y.is_nan())
        }
        ("string", "string") => js_bridge::js::string_units(a) == js_bridge::js::string_units(b),
        ("bigint", "bigint") => a == b,
        ("undefined", "undefined") => true,
        ("object", "object") => matches!(a, Value::Null) && matches!(b, Value::Null),
        ("boolean", "boolean") => a == b,
        _ => false,
    }
}

fn normalize_grok_cli_input_item(item: &Value) -> Result<Value, String> {
    // if (!item || typeof item !== "object" || Array.isArray(item)) return item
    if !js_truthy(item) || js_typeof(item) != "object" || matches!(item, Value::Array(_)) {
        return Ok(item.clone());
    }
    // const { internal_chat_message_metadata_passthrough: _m, ...clean } = item
    // ($object markers unwrap to the plain object JS actually sees.)
    let eff: &Value = if is_marker(item, "$object") {
        item.get("$object").map(|v| v as &Value).unwrap_or(item)
    } else {
        item
    };
    let clean = match eff {
        Value::Object(o) => {
            let mut m = Map::new();
            for (k, v) in o {
                if k != "internal_chat_message_metadata_passthrough" {
                    m.insert(k.clone(), v.clone());
                }
            }
            let mut v = Value::Object(m);
            // Re-wrap if the spread result itself looks like a marker, so
            // `index.cjs` revive keeps it a plain object.
            if is_marker(&v, "$utf16")
                || is_marker(&v, "$num")
                || is_marker(&v, "$bigint")
                || is_marker(&v, "$date")
                || is_marker(&v, "$bytes")
                || is_marker(&v, "$buffer")
                || is_marker(&v, "$map")
                || is_marker(&v, "$set")
                || is_marker(&v, "$undefined")
            {
                v = serde_json::json!({ "$object": v });
            }
            v
        }
        other => other.clone(),
    };

    let item_type = js_prop(item, "type")?;

    if str_is(&item_type, "reasoning") {
        let id = js_prop(item, "id")?;
        let enc = js_prop(item, "encrypted_content")?;
        if !(is_native_grok_cli_item_id(&id) && js_typeof(&enc) == "string") {
            return Ok(Value::Null);
        }
        return Ok(clean);
    }

    if str_is(&item_type, "custom_tool_call") {
        let call_id = js_or(&js_prop(item, "call_id")?, &js_prop(item, "id")?);
        let name_v = js_prop(item, "name")?;
        let name = if js_typeof(&name_v) == "string" {
            js_bridge::js::utf16_string(&js_trim_units(
                &js_bridge::js::string_units(&name_v).unwrap_or_default(),
            ))
        } else {
            js_bridge::js::undefined()
        };
        if !js_truthy(&call_id) || !js_truthy(&name) {
            return Ok(Value::Null);
        }
        // arguments: JSON.stringify({ input: stringifyGrokCliToolOutput(item.input ?? item.arguments) })
        let tool_out = stringify_grok_cli_tool_output(&js_qq(
            &js_prop(item, "input")?,
            &js_prop(item, "arguments")?,
        ))?;
        let mut args = String::from("{\"input\":");
        js_json_quote_units(&tool_out, &mut args);
        args.push('}');
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call".into()));
        o.insert("call_id".into(), call_id);
        o.insert("name".into(), name);
        o.insert("arguments".into(), Value::String(args));
        return Ok(Value::Object(o));
    }

    if str_is(&item_type, "custom_tool_call_output") || str_is(&item_type, "function_call_output") {
        let call_id = js_or(&js_prop(item, "call_id")?, &js_prop(item, "id")?);
        if !js_truthy(&call_id) {
            return Ok(Value::Null);
        }
        let out_units = stringify_grok_cli_tool_output(&js_prop(item, "output")?)?;
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call_output".into()));
        o.insert("call_id".into(), call_id);
        o.insert("output".into(), js_bridge::js::utf16_string(&out_units));
        return Ok(Value::Object(o));
    }

    if str_is(&item_type, "function_call") {
        let call_id = js_or(&js_prop(item, "call_id")?, &js_prop(item, "id")?);
        let name_v = js_prop(item, "name")?;
        let name = if js_typeof(&name_v) == "string" {
            js_bridge::js::utf16_string(&js_trim_units(
                &js_bridge::js::string_units(&name_v).unwrap_or_default(),
            ))
        } else {
            js_bridge::js::undefined()
        };
        if !js_truthy(&call_id) || !js_truthy(&name) {
            return Ok(Value::Null);
        }
        let mut o = Map::new();
        o.insert("type".into(), Value::String("function_call".into()));
        let id_v = js_prop(item, "id")?;
        if is_native_grok_cli_item_id(&id_v) {
            o.insert("id".into(), id_v);
        }
        o.insert("call_id".into(), call_id);
        o.insert("name".into(), name);
        let args_v = js_prop(item, "arguments")?;
        let arguments = if js_typeof(&args_v) == "string" {
            args_v
        } else {
            Value::String(js_json_stringify(&js_qq(
                &args_v,
                &Value::Object(Map::new()),
            ))?)
        };
        o.insert("arguments".into(), arguments);
        let status_v = js_prop(item, "status")?;
        if js_typeof(&status_v) == "string" {
            o.insert("status".into(), status_v);
        }
        return Ok(Value::Object(o));
    }

    Ok(clean)
}

/// `stringifyGrokCliToolOutput`: string → itself; undefined → "";
/// else `JSON.stringify(output)` (which throws on BigInt — propagated).
/// Returns UTF-16 units.
fn stringify_grok_cli_tool_output(output: &Value) -> Result<Vec<u16>, String> {
    if js_typeof(output) == "string" {
        return Ok(js_bridge::js::string_units(output).unwrap_or_default());
    }
    if is_undef(output) {
        return Ok(Vec::new());
    }
    js_json_stringify(output).map(|s| s.encode_utf16().collect())
}

/// `/^(?:rs|msg|fc)_[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i`
fn is_native_grok_cli_item_id(id: &Value) -> bool {
    if js_typeof(id) != "string" {
        return false;
    }
    let units = js_bridge::js::string_units(id).unwrap_or_default();
    let s = String::from_utf16_lossy(&units);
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
    let is_hex_i = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c.to_ascii_lowercase());
    let groups = [8usize, 4, 4, 4, 12];
    let mut i = prefix_len;
    for (gi, &len) in groups.iter().enumerate() {
        if i + len > b.len() || !b[i..i + len].iter().all(|&c| is_hex_i(c)) {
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
