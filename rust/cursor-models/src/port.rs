//! Port of `open-sse/services/cursorModels.js` (sync parse exports).
//!
//! `decodeVarint` / `decodeField` / `decodeMessage` from
//! `open-sse/utils/cursorProtobuf.js` are inlined (they are the only
//! cursorProtobuf dependency of this module). The fetch/cache/http2 half
//! (`getCursorModelsUrl`, `cacheKey`, `http2PostProto`, `fetchCursorCatalog`,
//! `resolveCursorModels`, `clearCursorModelCache`) stays JS-side.

use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS truthiness for wire values (marker-aware).
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                return n != 0.0 && !n.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            true
        }
    }
}

const JS_WS: &[char] = &[
    ' ', '\t', '\n', '\r', '\u{0b}', '\u{0c}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}',
    '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}',
    '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

/// `String.prototype.trim` — all JS whitespace is BMP, so char trim on a
/// well-formed Rust string matches UTF-16-unit trim.
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c| JS_WS.contains(&c))
}

fn type_error_reading(recv: &str, key: &str) -> String {
    format!("TypeError: Cannot read properties of {recv} (reading '{key}')")
}

// ---- JS ToInt32 / ToUint8 (for plain-array payloads) ------------------------

/// JS `ToNumber` for the JSON-representable subset (strings parse like JS).
fn js_to_number(v: &Value) -> f64 {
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
        Value::Array(items) => {
            // Array.prototype.toString → join(",") → ToNumber.
            let joined = items
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    Value::Bool(b) => b.to_string(),
                    Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
                    Value::String(s) => s.clone(),
                    _ => js_to_string_flat(x),
                })
                .collect::<Vec<_>>()
                .join(",");
            js_str_to_number(&joined)
        }
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                return n;
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return js_str_to_number(&String::from_utf16_lossy(&u));
            }
            f64::NAN
        }
    }
}

fn js_to_string_flat(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(_) => "[object Array]".into(), // unreachable via join
        Value::Object(_) => {
            if marker(v, "$date").is_some() {
                "Invalid Date".into()
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else {
                "[object Object]".into()
            }
        }
    }
}

/// JS `ToNumber(string)`: the whole trimmed string must be a valid
/// StrNumericLiteral — `ToNumber("1e")`/`ToNumber("inf")` are NaN, not a
/// parsed prefix.
fn js_str_to_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    let (neg, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let body = if rest.eq_ignore_ascii_case("infinity") {
        f64::INFINITY
    } else if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            u64::from_str_radix(hex, 16)
                .map(|v| v as f64)
                .unwrap_or(f64::NAN)
        } else {
            f64::NAN
        }
    } else if is_js_decimal_literal(rest) {
        rest.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    };
    if body.is_nan() {
        f64::NAN
    } else if neg {
        -body
    } else {
        body
    }
}

/// JS decimal literal grammar for ToNumber: `digits[.digits][e[+-]digits]`,
/// `.digits[exp]`, or `digits.` — the entire string must match.
fn is_js_decimal_literal(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut int_digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        int_digits += 1;
    }
    let mut frac_digits = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits == 0 && frac_digits == 0 {
        return false;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == bytes.len()
}

/// JS `ToInt32`.
fn js_to_int32(v: &Value) -> i64 {
    let n = js_to_number(v);
    if !n.is_finite() {
        return 0;
    }
    // ToInt32: truncate toward zero, modulo 2^32, signed.
    let t = n.trunc();
    let m = t.rem_euclid(4294967296.0);
    let r = if m >= 2147483648.0 {
        m - 4294967296.0
    } else {
        m
    };
    r as i64
}

/// JS `ToUint8` (for `Buffer.from(array)`).
fn js_to_uint8(v: &Value) -> u8 {
    let n = js_to_number(v);
    if !n.is_finite() {
        return 0;
    }
    (n.trunc().rem_euclid(256.0)) as u8
}

// ---- protobuf decode (inlined from cursorProtobuf.js) ----------------------
//
// `decodeMessage(data)` indexes `data[pos]` and slices `data.slice(a,b)`.
// The wire payload is a Uint8Array/Buffer, but JS semantics are reproduced
// for string and plain-array inputs too.

/// A byte/char/indexable container with JS `length`/`[i]`/`slice` semantics.
enum DInput {
    /// Uint8Array / Buffer payload: elements are 0-255.
    Bytes(Vec<u8>),
    /// String payload: elements are UTF-16 units; `[i]` yields a 1-unit string
    /// whose `& 0x7f`/`& 0x80` ToInt32 is nonzero only for ASCII digits.
    Units(Vec<u16>),
    /// Plain JS array payload: elements are arbitrary values stored as their
    /// ToInt32 (indexing/slicing both reduce to it).
    Ints(Vec<i64>),
}

/// A decoded field value: varint number, LEN/FIXED byte-ish slice, or null.
enum FVal {
    Num(i64),
    Data(DInput),
    Null,
}

struct FEntry {
    #[allow(dead_code)]
    wire_type: i32,
    value: FVal,
}

type Fields = HashMap<i32, Vec<FEntry>>;

impl DInput {
    fn len(&self) -> i64 {
        match self {
            DInput::Bytes(b) => b.len() as i64,
            DInput::Units(u) => u.len() as i64,
            DInput::Ints(i) => i.len() as i64,
        }
    }

    /// `data[pos]` as the operand of `b & 0x7f` / `b & 0x80` (ToInt32 applied).
    /// Out-of-range (incl. negative) → JS `undefined` → 0 in bitwise ops.
    fn elem(&self, pos: i64) -> i64 {
        if pos < 0 {
            return 0;
        }
        let i = pos as usize;
        match self {
            DInput::Bytes(b) => b.get(i).map(|&x| x as i64).unwrap_or(0),
            DInput::Units(u) => match u.get(i) {
                // ToInt32 of a 1-unit string: ASCII digit → value, else 0.
                Some(&c) if matches!(c, 0x30..=0x39) => (c - 0x30) as i64,
                _ => 0,
            },
            DInput::Ints(v) => v.get(i).copied().unwrap_or(0),
        }
    }

    /// `data.slice(start, end)` — TypedArray/String/Array slice index
    /// semantics: negatives count from the end, ends clamp to [0, len],
    /// end < start → empty.
    fn slice(&self, start: i64, end: i64) -> DInput {
        let len = self.len();
        let norm = |i: i64| -> i64 {
            let i = if i < 0 { len + i } else { i };
            i.clamp(0, len)
        };
        let (s, e) = (norm(start), norm(end));
        if e <= s {
            return match self {
                DInput::Bytes(_) => DInput::Bytes(Vec::new()),
                DInput::Units(_) => DInput::Units(Vec::new()),
                DInput::Ints(_) => DInput::Ints(Vec::new()),
            };
        }
        let (s, e) = (s as usize, e as usize);
        match self {
            DInput::Bytes(b) => DInput::Bytes(b[s..e].to_vec()),
            DInput::Units(u) => DInput::Units(u[s..e].to_vec()),
            DInput::Ints(v) => DInput::Ints(v[s..e].to_vec()),
        }
    }
}

/// `decodeVarint(buffer, offset)` → `[result, pos]` with JS int32 `|=`/`<<`
/// semantics (result is a signed 32-bit value stored sign-extended).
fn decode_varint(data: &DInput, offset: i64) -> (i64, i64) {
    let mut result: i32 = 0;
    let mut shift: i64 = 0;
    let mut pos = offset;
    while pos < data.len() {
        let b = data.elem(pos);
        // `(b & 0x7F) << shift` — JS << masks the count & 31; |= stays int32.
        let piece = ((b as i32) & 0x7f).wrapping_shl((shift & 31) as u32);
        result |= piece;
        pos += 1;
        if (b as i32) & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    (result as i64, pos)
}

/// `decodeField(buffer, offset)` → `[fieldNum, wireType, value, pos]`.
fn decode_field(data: &DInput, offset: i64) -> (Option<i32>, i32, FVal, i64) {
    if offset >= data.len() {
        return (None, 0, FVal::Null, offset);
    }
    let (tag, pos1) = decode_varint(data, offset);
    let field_num = (tag as i32) >> 3;
    let wire_type = (tag as i32) & 7;
    let (value, pos) = match wire_type {
        0 => {
            let (v, p) = decode_varint(data, pos1);
            (FVal::Num(v), p)
        }
        2 => {
            let (length, pos2) = decode_varint(data, pos1);
            (FVal::Data(data.slice(pos2, pos2 + length)), pos2 + length)
        }
        1 => (FVal::Data(data.slice(pos1, pos1 + 8)), pos1 + 8),
        5 => (FVal::Data(data.slice(pos1, pos1 + 4)), pos1 + 4),
        _ => (FVal::Null, pos1),
    };
    (Some(field_num), wire_type, value, pos)
}

/// `decodeMessage(data)` → `Map<fieldNum, [{wireType, value}]>`.
fn decode_message(data: &DInput) -> Fields {
    let mut fields: Fields = HashMap::new();
    let mut pos = 0i64;
    while pos < data.len() {
        let (field_num, wire_type, value, new_pos) = decode_field(data, pos);
        let Some(field_num) = field_num else { break };
        fields
            .entry(field_num)
            .or_default()
            .push(FEntry { wire_type, value });
        pos = new_pos;
    }
    fields
}

/// `Buffer.from(value).toString("utf8")` for a LEN/FIXED slice value.
fn buffer_to_string(d: &DInput) -> String {
    match d {
        DInput::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
        DInput::Units(u) => {
            // Buffer.from(string) utf8-encodes then decodes → identity for
            // the (lossy) JS string.
            String::from_utf16_lossy(u)
        }
        DInput::Ints(v) => {
            let bytes: Vec<u8> = v.iter().map(|x| js_to_uint8_value(*x)).collect();
            String::from_utf8_lossy(&bytes).into_owned()
        }
    }
}

/// ToUint8 of an already-ToInt32'd value (mod 256).
fn js_to_uint8_value(n: i64) -> u8 {
    (n.rem_euclid(256)) as u8
}

/// `firstString(fields, fieldNumber)`.
fn first_string(fields: &Fields, field_number: i32) -> String {
    let value = fields
        .get(&field_number)
        .and_then(|entries| entries.first())
        .map(|e| &e.value);
    match value {
        // `!value || typeof value === "number"` → ""
        None | Some(FVal::Null) | Some(FVal::Num(_)) => String::new(),
        Some(FVal::Data(d)) => buffer_to_string(d),
    }
}

/// `firstBool(fields, fieldNumber)` → `value === 1`.
fn first_bool(fields: &Fields, field_number: i32) -> bool {
    matches!(
        fields
            .get(&field_number)
            .and_then(|entries| entries.first())
            .map(|e| &e.value),
        Some(FVal::Num(1))
    )
}

// ---- payload → DInput ------------------------------------------------------

/// `decodeMessage(payload)` entry: `data.length` throws on null/undefined;
/// non-indexable values have `length === undefined` → empty decode.
fn as_dinput(v: &Value) -> Result<DInput, String> {
    if v.is_null() {
        return Err(type_error_reading("null", "length"));
    }
    if is_undef(v) {
        return Err(type_error_reading("undefined", "length"));
    }
    if let Some(b) = marker(v, "$bytes").or_else(|| marker(v, "$buffer")) {
        let bytes = b
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|x| {
                        js_bridge::js::as_number(x)
                            .map(|n| js_to_uint8(&json!(n)))
                            .unwrap_or(0)
                    })
                    .collect::<Vec<u8>>()
            })
            .unwrap_or_default();
        return Ok(DInput::Bytes(bytes));
    }
    if let Some(units) = js_bridge::js::string_units(v) {
        return Ok(DInput::Units(units));
    }
    match v {
        // INFALLIBLE: string_units returns Some for every Value::String.
        Value::String(_) => unreachable!("string_units covers plain strings"),
        Value::Array(items) => Ok(DInput::Ints(items.iter().map(js_to_int32).collect())),
        // Numbers, booleans, $num, $map/$set/$date/$bigint, plain objects:
        // `.length` is undefined → `pos < undefined` is false → empty decode.
        _ => Ok(DInput::Bytes(Vec::new())),
    }
}

// ---- model object helpers ---------------------------------------------------

/// `obj[key]` read with V8 null/undefined errors. Returns Ok(None) for
/// missing props and for primitives (boxing gives undefined).
fn get_prop<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if v.is_null() {
        return Err(type_error_reading("null", key));
    }
    if is_undef(v) {
        return Err(type_error_reading("undefined", key));
    }
    Ok(match v {
        Value::Object(_) | Value::Array(_) => v.as_object().and_then(|o| o.get(key)),
        _ => None,
    })
}

/// Whether a prop value is JS-truthy (missing → false).
fn prop_truthy(v: &Value, key: &str) -> Result<bool, String> {
    Ok(get_prop(v, key)?.is_some_and(js_truthy))
}

// ---- exports ----------------------------------------------------------------

/// `parseCursorUsableModels(payload)`.
pub fn parse_cursor_usable_models(payload: Value) -> Result<Value, String> {
    let data = as_dinput(&payload)?;
    let response = decode_message(&data);
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut models: Vec<Value> = Vec::new();
    let empty: Vec<FEntry> = Vec::new();
    for entry in response.get(&1).unwrap_or(&empty) {
        let FVal::Data(detail_bytes) = &entry.value else {
            continue; // `!entry?.value || typeof entry.value === "number"`
        };
        let detail = decode_message(detail_bytes);
        let id = js_trim(&first_string(&detail, 1)).to_string();
        if id.is_empty() || seen.contains(&id) {
            continue;
        }
        seen.insert(id.clone());
        let name = [4, 5, 3]
            .iter()
            .map(|&f| first_string(&detail, f))
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| id.clone());
        let name = js_trim(&name).to_string();
        models.push(json!({ "id": id, "name": name }));
    }
    Ok(Value::Array(models))
}

/// `parseCursorAvailableModels(payload)`.
pub fn parse_cursor_available_models(payload: Value) -> Result<Value, String> {
    let data = as_dinput(&payload)?;
    let response = decode_message(&data);
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut models: Vec<Value> = Vec::new();
    let empty: Vec<FEntry> = Vec::new();
    for entry in response.get(&2).unwrap_or(&empty) {
        let FVal::Data(fields_bytes) = &entry.value else {
            continue;
        };
        let fields = decode_message(fields_bytes);
        let id = js_trim(&first_string(&fields, 1)).to_string();
        if id.is_empty() || seen.contains(&id) {
            continue;
        }
        seen.insert(id.clone());
        models.push(json!({
            "id": id,
            "defaultOn": first_bool(&fields, 2),
            "isChatOnly": first_bool(&fields, 4),
            "supportsAgent": first_bool(&fields, 5),
            "isHidden": first_bool(&fields, 35),
        }));
    }
    Ok(Value::Array(models))
}

/// `mergeCursorModelFlags(models, payload)`.
pub fn merge_cursor_model_flags(models: Value, payload: Value) -> Result<Value, String> {
    let available = parse_cursor_available_models(payload)?;
    let available_arr = available.as_array().cloned().unwrap_or_default();
    if available_arr.is_empty() || !matches!(models, Value::Array(_)) {
        return Ok(models);
    }
    // `new Map(available.map(m => [m.id, m]))`
    let mut flags_by_id: Vec<(String, Value)> = Vec::new();
    for m in &available_arr {
        if let Some(Value::String(id)) = m.as_object().and_then(|o| o.get("id")) {
            flags_by_id.push((id.clone(), m.clone()));
        }
    }
    // Guarded above: non-array `models` already returned.
    let Value::Array(items) = &models else {
        return Ok(models);
    };
    let mut out = Vec::with_capacity(items.len());
    for model in items {
        // `flagsById.get(model.id)` — `model.id` throws on null/undefined.
        let id_val = get_prop(model, "id")?;
        let flags = id_val.and_then(|v| match v {
            Value::String(s) => flags_by_id
                .iter()
                .find(|(k, _)| k == s)
                .map(|(_, f)| f.clone()),
            Value::Object(_) => {
                // $utf16 string id — compare UTF-16 units.
                let units = js_bridge::js::string_units(v)?;
                flags_by_id
                    .iter()
                    .find(|(k, _)| {
                        js_bridge::js::string_units(&Value::String(k.clone()))
                            .is_some_and(|ku| ku == units)
                    })
                    .map(|(_, f)| f.clone())
            }
            _ => None,
        });
        match flags {
            None => out.push(model.clone()),
            Some(flags) => out.push(spread_merge(model, &flags)),
        }
    }
    Ok(Value::Array(out))
}

/// `{...model, ...flags}` — model's own enumerable props in order, then
/// flags' entries overwriting in place or appending.
fn spread_merge(model: &Value, flags: &Value) -> Value {
    let mut result = Map::new();
    // Own enumerable props of `model` (only plain objects can carry named
    // props through the wire; arrays → index keys, primitives → none).
    match model {
        Value::Object(o) if !is_marker_object(o) => {
            for (k, v) in o {
                result.insert(k.clone(), v.clone());
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                result.insert(i.to_string(), v.clone());
            }
        }
        Value::Object(_) => {
            // $bytes/$buffer → index keys like a Uint8Array spread.
            for key in ["$bytes", "$buffer"] {
                if let Some(arr) = marker(model, key).and_then(|m| m.as_array()) {
                    for (i, v) in arr.iter().enumerate() {
                        result.insert(i.to_string(), v.clone());
                    }
                }
            }
        }
        _ => {}
    }
    if let Some(fo) = flags.as_object() {
        for (k, v) in fo {
            // js_set_prop: overwrite keeps position, new appends.
            result.insert(k.clone(), v.clone());
        }
    }
    Value::Object(result)
}

fn is_marker_object(o: &Map<String, Value>) -> bool {
    o.len() == 1
        && o.keys().next().is_some_and(|k| {
            matches!(
                k.as_str(),
                "$undefined"
                    | "$utf16"
                    | "$num"
                    | "$bigint"
                    | "$date"
                    | "$bytes"
                    | "$buffer"
                    | "$map"
                    | "$set"
                    | "$aliasproto"
            )
        })
}

/// `resolveAutoModelSelection(models)`.
pub fn resolve_auto_model_selection(models: Value) -> Result<Value, String> {
    let Some(items) = models.as_array() else {
        return Ok(Value::Null);
    };
    if items.is_empty() {
        return Ok(Value::Null);
    }
    // `models.filter(m => m.supportsAgent && !m.isChatOnly && !m.isHidden)`
    let mut usable: Vec<&Value> = Vec::new();
    for m in items {
        if !prop_truthy(m, "supportsAgent")? {
            continue;
        }
        if prop_truthy(m, "isChatOnly")? {
            continue;
        }
        if prop_truthy(m, "isHidden")? {
            continue;
        }
        usable.push(m);
    }
    if usable.is_empty() {
        return Ok(Value::Null);
    }
    // `usable.find(m => m.defaultOn) || usable[0]`
    let preferred = usable
        .iter()
        .find(|m| prop_truthy(m, "defaultOn").unwrap_or(false))
        .copied()
        .unwrap_or(usable[0]);
    // `{ modelId: preferred.id, matchedBy: "auto-default" }` — modelId keeps
    // its own-property slot even when undefined (JSON.stringify drops it,
    // but `Object.keys`/`in` still see it — preserved via $undefined).
    let model_id = get_prop(preferred, "id")?;
    let mut out = Map::new();
    out.insert(
        "modelId".into(),
        model_id.cloned().unwrap_or_else(js_bridge::js::undefined),
    );
    out.insert("matchedBy".into(), json!("auto-default"));
    Ok(Value::Object(out))
}
