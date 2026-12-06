//! The Rust port of `open-sse/executors/cursor.js`.
//!
//! `isAgentCapableRequest`, `encodeKvClientMessage` and `tailOnlyCursorMessages`
//! are ported. `buildAgentRunFrame` (`crypto.randomUUID()` per call) and
//! `CursorExecutor` (http2/SSE/fetch) stay JS (`js_only`).
//!
//! `encodeField`/`encodeVarint` semantics mirror `rust/cursor-protobuf`
//! (`open-sse/utils/cursorProtobuf.js` delegates there), reproduced here so the
//! crate stays self-contained.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

use js_bridge::js;
// ─── JS value model ───────────────────────────────────────────────────────────

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    o.get(key)
}

fn is_undef(v: &Value) -> bool {
    js::is_undefined(v)
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js::string_units(v).is_some() {
                "string"
            } else if js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$undefined").is_some() {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// `obj?.[key]` / `obj?.key` — optional chaining: null/undefined → undefined,
/// never throws.
fn opt_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if is_undef(v) || v.is_null() {
        return None;
    }
    match js_typeof(v) {
        // Property reads on strings/primitives yield undefined in the JSON
        // domain (no indexed access is needed by the ported functions).
        "object" => v.as_object().and_then(|o| o.get(key)),
        _ => None,
    }
}

/// `.length` under optional chaining: arrays/strings/bytes → count; other
/// objects → the `length` property if present; null/undefined → undefined.
fn length_of(v: &Value) -> Option<Value> {
    if is_undef(v) || v.is_null() {
        return None;
    }
    match js_typeof(v) {
        "string" => Some(Value::from(
            js::string_units(v).map_or(0, |u| u.len()) as u64
        )),
        "object" => {
            if let Some(u) = js::string_units(v) {
                return Some(Value::from(u.len() as u64));
            }
            if let Value::Array(a) = v {
                return Some(Value::from(a.len() as u64));
            }
            if let Some(b) = marker(v, "$bytes").or_else(|| marker(v, "$buffer")) {
                return b.as_array().map(|a| Value::from(a.len() as u64));
            }
            v.as_object()
                .and_then(|o| o.get("length"))
                .cloned()
                .or(Some(js::undefined()))
        }
        _ => None,
    }
}

// ─── JS coercions ─────────────────────────────────────────────────────────────

/// JS string→number (trim, Infinity, hex/octal/binary, decimal/exponent).
fn js_str_to_number(units: &[u16]) -> f64 {
    let s = String::from_utf16_lossy(units);
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    let lower = t.to_ascii_lowercase();
    if lower == "infinity" || lower == "+infinity" {
        return f64::INFINITY;
    }
    if lower == "-infinity" {
        return f64::NEG_INFINITY;
    }
    if let Some(hex) = lower.strip_prefix("0x") {
        return i64::from_str_radix(hex, 16)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    if let Some(oct) = lower.strip_prefix("0o") {
        return i64::from_str_radix(oct, 8)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    if let Some(bin) = lower.strip_prefix("0b") {
        return i64::from_str_radix(bin, 2)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// JS `String(v)` → UTF-16 units (subset covering JSON-representable values).
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(u) = js::string_units(v) {
                Some(u)
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else if marker(v, "$date").is_some() {
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$map").is_some() {
                Some("[object Map]".encode_utf16().collect())
            } else if marker(v, "$set").is_some() {
                Some("[object Set]".encode_utf16().collect())
            } else {
                match v {
                    Value::Array(items) => {
                        let mut out = Vec::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(b',' as u16);
                            }
                            if !is_undef(x) && !x.is_null() {
                                out.extend(js_to_string_units(x)?);
                            }
                        }
                        Some(out)
                    }
                    _ => Some("[object Object]".encode_utf16().collect()),
                }
            }
        }
        "number" => Some(
            js::number_to_string(js_to_number(v))
                .encode_utf16()
                .collect(),
        ),
        "boolean" => Some(
            if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            }
            .encode_utf16()
            .collect(),
        ),
        "string" => Some(js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s.encode_utf16().collect()),
        _ => None,
    }
}

/// JS `Number(v)` / numeric coercion for the JSON-representable subset.
fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "number" => js::as_number(v).unwrap_or(f64::NAN),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                1.0
            } else {
                0.0
            }
        }
        "string" => js_str_to_number(&js::string_units(v).unwrap_or_default()),
        "undefined" => f64::NAN,
        "object" => {
            if v.is_null() {
                0.0
            } else if let Value::Array(_) = v {
                js_to_string_units(v)
                    .map(|u| js_str_to_number(&u))
                    .unwrap_or(f64::NAN)
            } else {
                js::as_number(v).unwrap_or(f64::NAN)
            }
        }
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// ECMAScript ToInt32.
fn to_int32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    let t = v.trunc();
    let m = t - (t / 4294967296.0).trunc() * 4294967296.0;
    let m = if m >= 2f64.powi(31) {
        m - 4294967296.0
    } else if m < -2f64.powi(31) {
        m + 4294967296.0
    } else {
        m
    };
    m as i32
}

/// ECMAScript ToUint32.
fn to_uint32(v: f64) -> u32 {
    to_int32(v) as u32
}

fn is_bigint(v: &Value) -> bool {
    js_typeof(v) == "bigint"
}

fn bigint_mix_err() -> String {
    "TypeError: Cannot mix BigInt and other types, use explicit conversions".into()
}

// ─── cursorProtobuf codec subset (encodeField/encodeVarint semantics) ─────────

const WT_VARINT: i64 = 0;
const WT_LEN: i64 = 2;

fn bytes_marker(bytes: Vec<u8>) -> Value {
    let mut o = Map::new();
    o.insert(
        "$bytes".into(),
        Value::Array(bytes.into_iter().map(Value::from).collect()),
    );
    Value::Object(o)
}

fn encode_varint_inner(v0: f64) -> Vec<u8> {
    let mut v = v0;
    let mut bytes: Vec<u8> = Vec::new();
    while v >= 128.0 {
        bytes.push(((to_int32(v) & 0x7F) | 0x80) as u8);
        v = (to_uint32(v) >> 7) as f64;
    }
    bytes.push((to_int32(v) & 0x7F) as u8);
    bytes
}

/// Raw bytes of a `$bytes`/`$buffer` marker (elements via ToNumber & 0xFF).
fn marker_bytes(v: &Value) -> Option<Vec<u8>> {
    let b = marker(v, "$bytes").or_else(|| marker(v, "$buffer"))?;
    Some(
        b.as_array()?
            .iter()
            .map(|x| {
                let n = js_to_number(x);
                if !n.is_finite() {
                    0u8
                } else {
                    n.trunc().rem_euclid(256.0) as u8
                }
            })
            .collect(),
    )
}

/// `encodeField(fieldNum, wireType, value)` — VARINT and LEN arms only
/// (the only wire types cursor.js uses here).
fn encode_field(field_num: &Value, wire_type: &Value, value: &Value) -> Result<Vec<u8>, String> {
    if is_bigint(field_num) || is_bigint(wire_type) {
        return Err(bigint_mix_err());
    }
    let fnum = to_int32(js_to_number(field_num));
    let wtype = to_int32(js_to_number(wire_type));
    let tag = (fnum.wrapping_shl(3)) | wtype;
    let mut tag_bytes = encode_varint_inner(tag as f64);

    let wt_strict = |n: i64| -> bool {
        js_typeof(wire_type) == "number" && js::as_number(wire_type).is_some_and(|x| x == n as f64)
    };
    if wt_strict(WT_VARINT) {
        if is_bigint(value) {
            return Err(bigint_mix_err());
        }
        let mut out = std::mem::take(&mut tag_bytes);
        out.extend(encode_varint_inner(js_to_number(value)));
        return Ok(out);
    }
    if wt_strict(WT_LEN) {
        let data: Vec<u8> = match js_typeof(value) {
            "string" => {
                let units = js::string_units(value).unwrap_or_default();
                String::from_utf16_lossy(&units).into_bytes()
            }
            "object" => {
                if marker(value, "$bytes").is_some() || marker(value, "$buffer").is_some() {
                    marker_bytes(value).unwrap_or_default()
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        let mut out = std::mem::take(&mut tag_bytes);
        out.extend(encode_varint_inner(data.len() as f64));
        out.extend(data);
        return Ok(out);
    }
    // FIXED64/FIXED32 unsupported here — cursor.js only uses LEN/VARINT.
    Ok(tag_bytes)
}

fn concat(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(p);
    }
    out
}

// ─── UTF-16 helpers ───────────────────────────────────────────────────────────

fn units_contains(units: &[u16], needle: &[u16]) -> bool {
    if needle.is_empty() {
        return true;
    }
    units.windows(needle.len()).any(|w| w == needle)
}

/// Strict `v === "lit"` for strings (units equality).
fn str_eq(v: &Value, lit: &str) -> bool {
    js_typeof(v) == "string"
        && js::string_units(v).is_some_and(|u| u == lit.encode_utf16().collect::<Vec<u16>>())
}

/// `m?.role === ROLE.X` — optional chaining + strict string equality.
fn role_is(m: &Value, role: &str) -> bool {
    match opt_get(m, "role") {
        Some(r) => str_eq(r, role),
        None => false,
    }
}

// ─── Exports ─────────────────────────────────────────────────────────────────

/// Port of `isAgentCapableRequest` (`open-sse/executors/cursor.js:81`).
pub fn is_agent_capable_request(body: serde_json::Value) -> Result<serde_json::Value, String> {
    // `body?.messages` — optional chaining, never throws.
    let messages = opt_get(&body, "messages");
    let items: &[Value] = match messages {
        Some(Value::Array(a)) => a.as_slice(),
        _ => return Ok(Value::Bool(false)),
    };
    if items.is_empty() {
        return Ok(Value::Bool(false));
    }
    // body.messages.every(...)
    for m in items {
        // `message?.content`
        let content = opt_get(m, "content");
        match content {
            Some(Value::Array(parts)) => {
                // content.every(isTextPart): `!part || part.type === "text" ||
                // typeof part === "string"`. `!part` short-circuits, so `part.type`
                // is only read on truthy values (primitives yield undefined).
                for part in parts {
                    let is_text_part = if !js_truthy(part) {
                        true
                    } else {
                        opt_get(part, "type").is_some_and(|t| str_eq(t, "text"))
                            || js_typeof(part) == "string"
                    };
                    if !is_text_part {
                        return Ok(Value::Bool(false));
                    }
                }
            }
            Some(c) => {
                // `message?.content == null || typeof message.content === "string"`
                if !(is_undef(c) || c.is_null() || js_typeof(c) == "string") {
                    return Ok(Value::Bool(false));
                }
            }
            None => {
                // `message?.content == null` → true → this message passes.
            }
        }
    }
    Ok(Value::Bool(true))
}

/// Port of `encodeKvClientMessage` (`open-sse/executors/cursor.js:242`).
pub fn encode_kv_client_message(
    kv_id: serde_json::Value,
    result_field: serde_json::Value,
    result_payload: serde_json::Value,
    metadata: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let mut parts: Vec<Vec<u8>> = Vec::new();
    // `if (kvId)` — JS truthiness.
    if js_truthy(&kv_id) {
        parts.push(encode_field(&Value::from(1), &Value::from(0), &kv_id)?);
    }
    // `resultPayload || new Uint8Array()`
    let payload = if js_truthy(&result_payload) {
        result_payload.clone()
    } else {
        Value::Array(Vec::new())
    };
    parts.push(encode_field(&result_field, &Value::from(2), &payload)?);
    // `metadata && metadata.length` — length via optional semantics; a
    // missing/non-numeric length is falsy.
    let meta_len = length_of(&metadata);
    let meta_len_truthy = meta_len.as_ref().is_some_and(js_truthy);
    if js_truthy(&metadata) && meta_len_truthy {
        parts.push(encode_field(&Value::from(4), &Value::from(2), &metadata)?);
    }

    // agentMessage(3, concatBuffers(...parts)) = encodeField(3, LEN, bytes)
    let inner = concat(&parts);
    let agent_msg = encode_field(&Value::from(3), &Value::from(2), &bytes_marker(inner))?;

    // wrapConnectRPCFrame(payload, compress=false): flags + BE32 len + payload
    let mut frame = Vec::with_capacity(5 + agent_msg.len());
    frame.push(0u8);
    let n = agent_msg.len() as u32;
    frame.push((n >> 24) as u8);
    frame.push((n >> 16) as u8);
    frame.push((n >> 8) as u8);
    frame.push(n as u8);
    frame.extend(agent_msg);
    Ok(bytes_marker(frame))
}

/// Port of `tailOnlyCursorMessages` (`open-sse/executors/cursor.js:399`).
pub fn tail_only_cursor_messages(messages: serde_json::Value) -> Result<serde_json::Value, String> {
    // `if (!Array.isArray(messages) || messages.length === 0) return messages || [];`
    let items: &[Value] = match &messages {
        Value::Array(a) => a.as_slice(),
        _ => {
            return Ok(if js_truthy(&messages) {
                messages
            } else {
                Value::Array(Vec::new())
            });
        }
    };
    if items.is_empty() {
        return Ok(if js_truthy(&messages) {
            messages
        } else {
            Value::Array(Vec::new())
        });
    }

    // systemMessages: role === "system" && !String(content || "").includes("[9router]")
    let mut system_out: Vec<Value> = Vec::new();
    let mut chat: Vec<&Value> = Vec::new();
    for m in items {
        if role_is(m, "system") {
            // `String(message?.content || "")` — content falsy → "".
            let content = opt_get(m, "content").cloned().unwrap_or_else(js::undefined);
            let hay = if js_truthy(&content) {
                js_to_string_units(&content).unwrap_or_default()
            } else {
                Vec::new()
            };
            let needle: Vec<u16> = "[9router]".encode_utf16().collect();
            if !units_contains(&hay, &needle) {
                system_out.push(m.clone());
            }
        } else {
            chat.push(m);
        }
    }

    // anchor: last index with role user|tool
    let mut anchor: i64 = chat.len() as i64 - 1;
    for i in (0..chat.len()).rev() {
        if role_is(chat[i], "user") || role_is(chat[i], "tool") {
            anchor = i as i64;
            break;
        }
    }
    let tail_start = if anchor > 0
        && chat
            .get((anchor - 1) as usize)
            .is_some_and(|m| role_is(m, "assistant"))
    {
        anchor - 1
    } else {
        anchor
    };
    let start = tail_start.max(0) as usize;
    let tail: Vec<Value> = chat[start..].iter().map(|m| (*m).clone()).collect();

    let note_content = format!(
        "[9router] Long session: {} messages trimmed to the latest turn. Answer the current request; re-read files if needed.",
        items.len()
    );
    let mut note = Map::new();
    note.insert("role".to_string(), Value::String("system".into()));
    note.insert("content".to_string(), Value::String(note_content));

    let mut out = system_out;
    out.push(Value::Object(note));
    out.extend(tail);
    Ok(Value::Array(out))
}

/// Port of `buildAgentRunFrame` (`open-sse/executors/cursor.js:114`).
/// js_only: `crypto.randomUUID()` per invocation — nondeterministic; also
/// pulls `encodeMcpTools`. Stays JS-side.
pub fn build_agent_run_frame(
    messages: serde_json::Value,
    model: serde_json::Value,
    tools: Option<serde_json::Value>,
    reasoning_effort: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&messages, &model, &tools, &reasoning_effort);
    Err("js_only: crypto.randomUUID() + encodeMcpTools; stays in JS".to_string())
}
