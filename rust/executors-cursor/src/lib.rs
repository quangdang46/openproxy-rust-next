//! Cursor executor pure helpers — `open-sse/executors/cursor.js`.
//!
//! Real-Rust port migrated off the rust-anything JS-semantics scaffold.
//! Reference behavior: the JS module at
//! `js/9router/open-sse/executors/cursor.js`.
//!
//! Ported surface (the `CursorExecutor` http2/SSE class and
//! `buildAgentRunFrame` — `crypto.randomUUID()` + `encodeMcpTools` —
//! stay JS, `js_only` in `rust-anything.json`):
//!
//! - [`is_agent_capable_request`] — every message must have only text
//!   content (or none) for the agent-capable fast path.
//! - [`encode_kv_client_message`] — protobuf `KvClientMessage` wrapped
//!   in a connect-RPC frame; returns the raw frame bytes.
//! - [`tail_only_cursor_messages`] — trims long sessions to the latest
//!   turn, keeping unmarked system messages plus a `[9router]` note.
//!
//! Boundary types: request/response payloads are `&serde_json::Value`
//! because the JS originals accept arbitrary parsed JSON and apply
//! full JS coercion (`?.`, truthiness, `String()`, `Number()`).
//! `encode_kv_client_message` returns `Vec<u8>` — the recorded wire
//! shape is `{"$bytes": […]}` (`to_value_bytes` helper reproduces it
//! for tests/JS callers).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (239 cases); `tests/unit.rs`
//! covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, `{"$bigint":…}`,
//!   `{"$utf16":…}`, `{"$bytes":…}`, `{"$buffer":…}`, `{"$date":…}`, `{"$map":…}`,
//!   `{"$set":…}`) are rust-anything wire artifacts; the typed API
//!   treats them as ordinary objects. Marker-bearing cases are skipped
//!   and counted. Notably `Uint8Array` payloads (`$bytes`/`$buffer`)
//!   have no JSON representation — string payloads still encode their
//!   UTF-16→UTF-8 bytes exactly.
//! - **`js_str_to_number`** mirrors the scaffold port (Rust `trim`,
//!   ASCII-lowercase `Infinity`, `0x`/`0o`/`0b` radix via `i64`,
//!   `f64` parse) — exotic JS-whitespace forms can diverge; unreachable
//!   with real payloads.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. They contain the JS-semantics engine and are
//! slated for deletion — see the feature comment in `Cargo.toml`.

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

use serde_json::{Map, Value};

// ─── JS value model (plain-JSON domain) ──────────────────────────────────────

/// JS truthiness over plain JSON: `null`, `false`, `0`, `-0`, `NaN` and
/// `""` are falsy; everything else (incl. empty arrays/objects) truthy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj?.key` — optional chaining: null/absent → `None`; only plain
/// objects have properties (arrays/primitives yield `None`, matching
/// JS `undefined` for named keys).
fn opt_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if v.is_null() {
        return None;
    }
    v.as_object()?.get(key)
}

/// `.length` under optional chaining: strings/arrays → element count
/// (UTF-16 units for strings); objects → their `length` property or
/// `undefined`; null/absent → `None`.
fn length_of(v: &Value) -> Option<Value> {
    if v.is_null() {
        return None;
    }
    match v {
        Value::String(s) => Some(Value::from(s.encode_utf16().count() as u64)),
        Value::Array(a) => Some(Value::from(a.len() as u64)),
        Value::Object(o) => o.get("length").cloned().or(Some(Value::Null)),
        _ => None,
    }
}

// ─── JS coercions ─────────────────────────────────────────────────────────────

/// JS string→number (trim, Infinity, hex/octal/binary, decimal/exponent).
/// Mirrors the scaffold port: Rust `trim`, ASCII-lowercase `Infinity`,
/// `0x`/`0o`/`0b` radix via `i64`, `f64` parse.
fn js_str_to_number(s: &str) -> f64 {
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

/// JS `String(v)` over plain JSON.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n
            .as_f64()
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(items) => {
            let mut out = String::new();
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                // JS array join: null/undefined → "".
                if !x.is_null() {
                    out.push_str(&js_to_string(x));
                }
            }
            out
        }
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JS `Number(v)` / numeric coercion for the plain-JSON domain.
fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::String(s) => js_str_to_number(s),
        Value::Null => 0.0,
        Value::Array(_) => js_str_to_number(&js_to_string(v)),
        Value::Object(_) => f64::NAN,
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

// ─── cursorProtobuf codec subset (encodeField/encodeVarint semantics) ─────────

const WT_VARINT: i64 = 0;
const WT_LEN: i64 = 2;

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

/// `encodeField(fieldNum, wireType, value)` — VARINT and LEN arms only
/// (the only wire types cursor.js uses here). `field_num`/`wire_type`
/// go through `Number()` coercion; the strict `wireType === 0|2`
/// checks are numeric equality on the *original* value.
fn encode_field(field_num: &Value, wire_type: &Value, value: &Value) -> Vec<u8> {
    let fnum = to_int32(js_to_number(field_num));
    let wtype = to_int32(js_to_number(wire_type));
    let tag = (fnum.wrapping_shl(3)) | wtype;
    let mut tag_bytes = encode_varint_inner(tag as f64);

    let wt_strict = |n: i64| -> bool {
        matches!(wire_type, Value::Number(x) if x.as_f64() == Some(n as f64))
    };
    if wt_strict(WT_VARINT) {
        let mut out = std::mem::take(&mut tag_bytes);
        out.extend(encode_varint_inner(js_to_number(value)));
        return out;
    }
    if wt_strict(WT_LEN) {
        let data: Vec<u8> = match value {
            // LEN strings encode their UTF-16→UTF-8 bytes.
            Value::String(s) => s.clone().into_bytes(),
            // Uint8Array/Buffer payloads have no JSON representation —
            // plain objects encode as empty (the scaffold's non-marker
            // object arm did the same).
            Value::Object(_) | Value::Array(_) | Value::Number(_) | Value::Bool(_)
            | Value::Null => Vec::new(),
        };
        let mut out = std::mem::take(&mut tag_bytes);
        out.extend(encode_varint_inner(data.len() as f64));
        out.extend(data);
        return out;
    }
    // FIXED64/FIXED32 unsupported here — cursor.js only uses LEN/VARINT.
    tag_bytes
}

fn concat(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(p);
    }
    out
}

// ─── UTF-16 helpers ───────────────────────────────────────────────────────────

/// Strict `v === "lit"` for strings.
fn str_eq(v: &Value, lit: &str) -> bool {
    matches!(v, Value::String(s) if s == lit)
}

/// `m?.role === ROLE.X` — optional chaining + strict string equality.
fn role_is(m: &Value, role: &str) -> bool {
    opt_get(m, "role").is_some_and(|r| str_eq(r, role))
}

// ─── Exports ─────────────────────────────────────────────────────────────────

/// `isAgentCapableRequest(body)` — true when `body.messages` is a
/// non-empty array whose every message has only text content (or no
/// content). Infallible: `?.`/`== null` never throw.
pub fn is_agent_capable_request(body: &Value) -> bool {
    // `body?.messages`
    let Some(Value::Array(items)) = opt_get(body, "messages") else {
        return false;
    };
    if items.is_empty() {
        return false;
    }
    // body.messages.every(...)
    for m in items {
        // `message?.content`
        match opt_get(m, "content") {
            Some(Value::Array(parts)) => {
                // content.every(isTextPart): `!part || part.type === "text" ||
                // typeof part === "string"`. `!part` short-circuits, so
                // `part.type` is only read on truthy values.
                for part in parts {
                    let is_text_part = if !js_truthy(part) {
                        true
                    } else {
                        opt_get(part, "type").is_some_and(|t| str_eq(t, "text"))
                            || matches!(part, Value::String(_))
                    };
                    if !is_text_part {
                        return false;
                    }
                }
            }
            Some(c) => {
                // `message?.content == null || typeof message.content === "string"`
                if !(c.is_null() || matches!(c, Value::String(_))) {
                    return false;
                }
            }
            None => {
                // `message?.content == null` → true → this message passes.
            }
        }
    }
    true
}

/// `encodeKvClientMessage(kvId, resultField, resultPayload, metadata)` —
/// protobuf `KvClientMessage` wrapped in a connect-RPC frame.
///
/// Returns the raw frame bytes (`flags=0` + big-endian u32 length +
/// payload). `result_field` is the protobuf field number for the
/// payload (callers pass `1` or `2`); `metadata` is emitted as field 4
/// only when truthy with a truthy `.length`.
///
/// Infallible over plain JSON: the scaffold's only error path was
/// BigInt mixing, which cannot occur without wire markers.
pub fn encode_kv_client_message(
    kv_id: &Value,
    result_field: &Value,
    result_payload: &Value,
    metadata: &Value,
) -> Vec<u8> {
    let mut parts: Vec<Vec<u8>> = Vec::new();
    // `if (kvId)` — JS truthiness; field 1 VARINT.
    if js_truthy(kv_id) {
        parts.push(encode_field(&Value::from(1), &Value::from(0), kv_id));
    }
    // `resultPayload || new Uint8Array()` — empty payload encodes as a
    // zero-length LEN field.
    let empty_payload = Value::Array(Vec::new());
    let payload = if js_truthy(result_payload) {
        result_payload
    } else {
        &empty_payload
    };
    parts.push(encode_field(result_field, &Value::from(2), payload));
    // `metadata && metadata.length` — a missing/non-numeric length is falsy.
    let meta_len_truthy = length_of(metadata).as_ref().is_some_and(js_truthy);
    if js_truthy(metadata) && meta_len_truthy {
        parts.push(encode_field(&Value::from(4), &Value::from(2), metadata));
    }

    // agentMessage(3, concatBuffers(...parts)) = encodeField(3, LEN, bytes)
    let inner = concat(&parts);
    let mut agent_field = encode_varint_inner((3i64 << 3 | 2) as f64);
    agent_field.extend(encode_varint_inner(inner.len() as f64));
    agent_field.extend(inner);

    // wrapConnectRPCFrame(payload, compress=false): flags + BE32 len + payload
    let mut frame = Vec::with_capacity(5 + agent_field.len());
    frame.push(0u8);
    let n = agent_field.len() as u32;
    frame.push((n >> 24) as u8);
    frame.push((n >> 16) as u8);
    frame.push((n >> 8) as u8);
    frame.push(n as u8);
    frame.extend(agent_field);
    frame
}

/// `tailOnlyCursorMessages(messages)` — trims long sessions to the
/// latest turn. Returns the input unchanged when it is not a non-empty
/// array (`messages || []` for falsy non-arrays).
pub fn tail_only_cursor_messages(messages: &Value) -> Value {
    // `if (!Array.isArray(messages) || messages.length === 0) return messages || [];`
    let Value::Array(items) = messages else {
        return if js_truthy(messages) {
            messages.clone()
        } else {
            Value::Array(Vec::new())
        };
    };
    if items.is_empty() {
        return if js_truthy(messages) {
            messages.clone()
        } else {
            Value::Array(Vec::new())
        };
    }

    // systemMessages: role === "system" && !String(content || "").includes("[9router]")
    let mut system_out: Vec<Value> = Vec::new();
    let mut chat: Vec<&Value> = Vec::new();
    for m in items {
        if role_is(m, "system") {
            // `String(message?.content || "")` — content falsy → "".
            let hay = match opt_get(m, "content") {
                Some(c) if js_truthy(c) => js_to_string(c),
                _ => String::new(),
            };
            if !hay.contains("[9router]") {
                system_out.push(m.clone());
            }
            // [9router]-marked system messages are dropped entirely.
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
    Value::Array(out)
}

/// The recorded wire shape for [`encode_kv_client_message`]'s result:
/// `{"$bytes": [b0, b1, …]}`.
pub fn bytes_to_value(bytes: &[u8]) -> Value {
    let mut o = Map::new();
    o.insert(
        "$bytes".into(),
        Value::Array(bytes.iter().map(|b| Value::from(*b)).collect()),
    );
    Value::Object(o)
}
