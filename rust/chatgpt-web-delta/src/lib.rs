//! Real Rust API for the ChatGPT Web `delta_encoding: v1` codec.
//!
//! Port of 9router `open-sse/executors/chatgpt-web/deltaV1.js`, migrated off
//! the rust-anything JS-semantics scaffold. Two pieces:
//!
//! - [`parse_chatgpt_web_encoded_item`] — the SSE event parser (the JS
//!   `parseChatGptWebEncodedItem` export).
//! - [`ChatGptWebDeltaDecoder`] — the stateful document patcher, replacing
//!   the JS `ChatGptWebDeltaV1Decoder` class. Decoder state is explicit
//!   struct fields instead of the serializable `{document,lastPath,
//!   lastOperation,streamDone}` wire object.
//!
//! Domain notes:
//! - The patched document is a `serde_json::Value`. Values produced by the
//!   embedded JS-`JSON.parse` engine can carry the shared wire markers
//!   (`$utf16`, `$utf16obj`, `$num`, `$undefined`) for strings/numbers JSON
//!   cannot express; all patcher helpers are marker-aware via `js-bridge`.
//! - `event`/`data` on [`SseEvent`] are Rust `String`s (UTF-16 → UTF-8).
//!   Lone surrogates in the raw SSE text are lossy-converted (U+FFFD); the
//!   `json` field is still parsed from the exact UTF-16 units, so parsed
//!   payloads keep full fidelity.
//! - `ingest` mirrors the JS class: mutations applied before an error
//!   persist in the decoder (the JS original returns the partially-mutated
//!   state alongside the error). Errors surface as `Err(String)` carrying
//!   the JS exception message (which may start with `"TypeError: "` — the
//!   JS wrapper rethrows `TypeError` vs `Error` based on that prefix).
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md §5):
//! - **`&str` input.** JS `encodedItem.replace` accepted only strings and
//!   threw `TypeError` for every other type (11 of 12 recorded cases are
//!   exactly those throws). Non-string inputs are unrepresentable.
//! - **Infallible parse.** For string input the SSE parser cannot throw —
//!   malformed `data:` JSON yields `json: None`, matching `JSON.parse`'s
//!   `.ok()`-style swallow in the original.
//! - **Lossy `event`/`data` strings.** Lone-surrogate code units become
//!   U+FFFD in the `String` fields; they cannot occur in `json` (parsed
//!   from units) and cannot collide with the ASCII event names compared
//!   internally.
//! - **JSON depth.** The embedded parser keeps the JS 10 000-depth cap;
//!   `serde_json` argument decoding (compat layer only) uses
//!   `unbounded_depth` like the other crates.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/.../deltaV1.js` keep working during
//! the JS→Rust transition. They contain the JS-semantics engine and are
//! slated for deletion — see the feature comment in `Cargo.toml`.

use js_bridge::js::{
    as_number, is_undefined, number, number_to_string, string_units, undefined as js_undefined,
    utf16_string,
};
use serde_json::{Map, Value};

// ---- shared JS-value helpers (marker-aware, pure Rust via js-bridge) ---------

fn is_undef(v: &Value) -> bool {
    is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `typeof` for the marker-carrying wire values.
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if string_units(v).is_some() {
                "string"
            } else if as_number(v).is_some() {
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

fn is_record(v: &Value) -> bool {
    js_typeof(v) == "object" && !v.is_null() && !matches!(v, Value::Array(_))
}

/// Own-property lookup by UTF-16 units (handles `$utf16obj` keys).
fn member_get<'a>(v: &'a Value, key_units: &[u16]) -> Option<&'a Value> {
    if let Some(entries) = marker(v, "$utf16obj").and_then(|e| e.as_array()) {
        for pair in entries {
            if let Some(arr) = pair.as_array()
                && arr.len() == 2
                && let Some(u) = string_units(&arr[0])
                && u == key_units
            {
                return Some(&arr[1]);
            }
        }
        return None;
    }
    let o = v.as_object()?;
    o.iter()
        .find(|(k, _)| k.encode_utf16().eq(key_units.iter().copied()))
        .map(|(_, val)| val)
}

/// `String(v)` for error interpolation (JSON-domain subset).
fn js_str_lossy(v: &Value) -> String {
    match js_typeof(v) {
        "string" => string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        "number" => as_number(v)
            .map(number_to_string)
            .unwrap_or_default(),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string(),
        "boolean" => match v {
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        },
        "undefined" => "undefined".into(),
        _ => {
            if v.is_null() {
                "null".into()
            } else if let Value::Array(a) = v {
                a.iter().map(js_str_lossy).collect::<Vec<_>>().join(",")
            } else {
                "[object Object]".into()
            }
        }
    }
}

fn units_str(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn ascii_units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn units_eq_str(units: &[u16], s: &str) -> bool {
    units == s.encode_utf16().collect::<Vec<_>>().as_slice()
}

fn value_str_eq(v: &Value, s: &str) -> bool {
    js_typeof(v) == "string" && string_units(v).is_some_and(|u| units_eq_str(&u, s))
}

// ---- JS JSON.parse -------------------------------------------------------------
//
// A compact `JSON.parse` engine operating on UTF-16 units, ported verbatim
// from the scaffold `port.rs`: strings with lone surrogates become `$utf16`
// markers, objects with non-UTF-16 keys become `$utf16obj`, and non-finite
// numbers become `$num`. This is domain behavior (JS `JSON.parse`
// semantics), not transport scaffolding.

struct JsonParser<'a> {
    units: &'a [u16],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn ws(&mut self) {
        while self.pos < self.units.len()
            && matches!(self.units[self.pos], 0x20 | 0x09 | 0x0A | 0x0D)
        {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<u16> {
        self.units.get(self.pos).copied()
    }
    fn expect(&mut self, u: u16) -> Result<(), ()> {
        if self.peek() == Some(u) {
            self.pos += 1;
            Ok(())
        } else {
            Err(())
        }
    }
    fn literal(&mut self, word: &[u16]) -> Result<(), ()> {
        if self.units.len() - self.pos >= word.len()
            && &self.units[self.pos..self.pos + word.len()] == word
        {
            self.pos += word.len();
            Ok(())
        } else {
            Err(())
        }
    }
    fn parse_value(&mut self, depth: usize) -> Result<Value, ()> {
        if depth > 10000 {
            return Err(());
        }
        self.ws();
        let c = self.peek().ok_or(())?;
        if c == b'{' as u16 {
            self.parse_object(depth)
        } else if c == b'[' as u16 {
            self.parse_array(depth)
        } else if c == b'"' as u16 {
            self.parse_string().map(value_from_units)
        } else if c == b't' as u16 {
            self.literal(&u16s("true"))?;
            Ok(Value::Bool(true))
        } else if c == b'f' as u16 {
            self.literal(&u16s("false"))?;
            Ok(Value::Bool(false))
        } else if c == b'n' as u16 {
            self.literal(&u16s("null"))?;
            Ok(Value::Null)
        } else {
            self.parse_number()
        }
    }
    fn parse_object(&mut self, depth: usize) -> Result<Value, ()> {
        self.expect(b'{' as u16)?;
        self.ws();
        // (key_units, value) pairs; dedup by units, last value wins at first position.
        let mut pairs: Vec<(Vec<u16>, Value)> = Vec::new();
        let mut index: std::collections::HashMap<Vec<u16>, usize> =
            std::collections::HashMap::new();
        if self.peek() == Some(b'}' as u16) {
            self.pos += 1;
        } else {
            loop {
                self.ws();
                let key = self.parse_string_units()?;
                self.ws();
                self.expect(b':' as u16)?;
                let val = self.parse_value(depth + 1)?;
                if let Some(&i) = index.get(&key) {
                    pairs[i].1 = val;
                } else {
                    index.insert(key.clone(), pairs.len());
                    pairs.push((key, val));
                }
                self.ws();
                let c = self.peek().ok_or(())?;
                if c == b',' as u16 {
                    self.pos += 1;
                } else if c == b'}' as u16 {
                    self.pos += 1;
                    break;
                } else {
                    return Err(());
                }
            }
        }
        // Emit plain object when every key is well-formed; else $utf16obj.
        let mut all_ok = true;
        for (k, _) in &pairs {
            if String::from_utf16(k).is_err() {
                all_ok = false;
                break;
            }
        }
        if all_ok {
            let mut o = Map::new();
            for (k, v) in pairs {
                o.insert(String::from_utf16(&k).unwrap(), v);
            }
            Ok(Value::Object(o))
        } else {
            let entries: Vec<Value> = pairs
                .into_iter()
                .map(|(k, v)| Value::Array(vec![value_from_units(k), v]))
                .collect();
            let mut o = Map::new();
            o.insert("$utf16obj".into(), Value::Array(entries));
            Ok(Value::Object(o))
        }
    }
    fn parse_array(&mut self, depth: usize) -> Result<Value, ()> {
        self.expect(b'[' as u16)?;
        self.ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']' as u16) {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value(depth + 1)?);
            self.ws();
            let c = self.peek().ok_or(())?;
            if c == b',' as u16 {
                self.pos += 1;
            } else if c == b']' as u16 {
                self.pos += 1;
                break;
            } else {
                return Err(());
            }
        }
        Ok(Value::Array(items))
    }
    fn hex4(&mut self) -> Result<u16, ()> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let c = self.peek().ok_or(())?;
            let d = if (b'0' as u16..=b'9' as u16).contains(&c) {
                c - b'0' as u16
            } else if (b'a' as u16..=b'f' as u16).contains(&c) {
                c - b'a' as u16 + 10
            } else if (b'A' as u16..=b'F' as u16).contains(&c) {
                c - b'A' as u16 + 10
            } else {
                return Err(());
            };
            v = v * 16 + d as u32;
            self.pos += 1;
        }
        Ok(v as u16)
    }
    fn parse_string_units(&mut self) -> Result<Vec<u16>, ()> {
        self.expect(b'"' as u16)?;
        let mut out = Vec::new();
        loop {
            let c = self.peek().ok_or(())?;
            self.pos += 1;
            if c == b'"' as u16 {
                return Ok(out);
            } else if c == b'\\' as u16 {
                let e = self.peek().ok_or(())?;
                self.pos += 1;
                if e == b'"' as u16 {
                    out.push(0x22);
                } else if e == b'\\' as u16 {
                    out.push(0x5C);
                } else if e == b'/' as u16 {
                    out.push(0x2F);
                } else if e == b'b' as u16 {
                    out.push(0x08);
                } else if e == b'f' as u16 {
                    out.push(0x0C);
                } else if e == b'n' as u16 {
                    out.push(0x0A);
                } else if e == b'r' as u16 {
                    out.push(0x0D);
                } else if e == b't' as u16 {
                    out.push(0x09);
                } else if e == b'u' as u16 {
                    out.push(self.hex4()?);
                } else {
                    return Err(());
                }
            } else if (0x00..=0x1F).contains(&c) {
                return Err(());
            } else {
                out.push(c);
            }
        }
    }
    fn parse_string(&mut self) -> Result<Vec<u16>, ()> {
        self.parse_string_units()
    }
    fn parse_number(&mut self) -> Result<Value, ()> {
        let start = self.pos;
        if self.peek() == Some(b'-' as u16) {
            self.pos += 1;
        }
        let c = self.peek().ok_or(())?;
        if c == b'0' as u16 {
            self.pos += 1;
        } else if (b'1' as u16..=b'9' as u16).contains(&c) {
            while matches!(self.peek(), Some(d) if (b'0' as u16..=b'9' as u16).contains(&d)) {
                self.pos += 1;
            }
        } else {
            return Err(());
        }
        if self.peek() == Some(b'.' as u16) {
            self.pos += 1;
            let ds = self.pos;
            while matches!(self.peek(), Some(c) if (b'0' as u16..=b'9' as u16).contains(&c)) {
                self.pos += 1;
            }
            if self.pos == ds {
                return Err(());
            }
        }
        if self.peek() == Some(b'e' as u16) || self.peek() == Some(b'E' as u16) {
            self.pos += 1;
            if self.peek() == Some(b'+' as u16) || self.peek() == Some(b'-' as u16) {
                self.pos += 1;
            }
            let ds = self.pos;
            while matches!(self.peek(), Some(c) if (b'0' as u16..=b'9' as u16).contains(&c)) {
                self.pos += 1;
            }
            if self.pos == ds {
                return Err(());
            }
        }
        let text: String = self.units[start..self.pos]
            .iter()
            .map(|&u| char::from_u32(u as u32).unwrap_or('\u{FFFD}'))
            .collect();
        let n: f64 = text.parse().map_err(|_| ())?;
        Ok(number(n))
    }
}

/// `JSON.parse(str)` → Value, or `Err(())` on SyntaxError.
fn js_json_parse(units: &[u16]) -> Result<Value, ()> {
    let mut p = JsonParser { units, pos: 0 };
    let v = p.parse_value(0)?;
    p.ws();
    if p.pos != units.len() {
        return Err(());
    }
    Ok(v)
}

fn value_from_units(units: Vec<u16>) -> Value {
    match String::from_utf16(&units) {
        Ok(s) => Value::String(s),
        Err(_) => {
            let mut o = Map::new();
            o.insert(
                "$utf16".into(),
                Value::Array(units.into_iter().map(Value::from).collect()),
            );
            Value::Object(o)
        }
    }
}

// ---- delta decoder --------------------------------------------------------------

const UNSAFE_SEGMENTS: [&str; 3] = ["__proto__", "constructor", "prototype"];

fn is_unsafe_units(u: &[u16]) -> bool {
    UNSAFE_SEGMENTS
        .iter()
        .any(|s| u == s.encode_utf16().collect::<Vec<_>>().as_slice())
}

/// `assertSafeValue` — recursive unsafe-key scan.
fn assert_safe_value(v: &Value) -> Result<(), String> {
    match v {
        Value::Array(a) => {
            for item in a {
                assert_safe_value(item)?;
            }
            Ok(())
        }
        Value::Object(o) => {
            if marker(v, "$utf16obj").is_some() {
                // $utf16obj keys are lone-surrogate strings — never the ASCII
                // unsafe names; recurse into values only.
                if let Some(entries) = o.get("$utf16obj").and_then(|e| e.as_array()) {
                    for pair in entries {
                        if let Some(arr) = pair.as_array() {
                            for item in arr.iter().skip(1) {
                                assert_safe_value(item)?;
                            }
                        }
                    }
                }
                return Ok(());
            }
            for (k, item) in o {
                if UNSAFE_SEGMENTS.contains(&k.as_str()) {
                    return Err(format!("Unsafe object key in ChatGPT Web delta: {}", k));
                }
                assert_safe_value(item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// `appendValue(current, incoming)` — current is a real value (null/undefined
/// clone the incoming).
fn append_value(current: &Value, incoming: &Value) -> Result<Value, String> {
    assert_safe_value(incoming)?;
    if current.is_null() || is_undef(current) {
        return Ok(incoming.clone());
    }
    if js_typeof(current) == "string" && js_typeof(incoming) == "string" {
        let mut u = string_units(current).unwrap_or_default();
        u.extend(string_units(incoming).unwrap_or_default());
        return Ok(utf16_string(&u));
    }
    if let Value::Array(cur) = current {
        let mut result = cur.clone();
        if let Value::Array(inc) = incoming {
            for item in inc {
                result.push(item.clone());
            }
        } else {
            result.push(incoming.clone());
        }
        return Ok(Value::Array(result));
    }
    if is_record(current) && is_record(incoming) {
        let mut merged = match current {
            Value::Object(o) => o.clone(),
            _ => Map::new(),
        };
        if let Value::Object(io) = incoming {
            for (k, v) in io {
                merged.insert(k.clone(), v.clone());
            }
        }
        return Ok(Value::Object(merged));
    }
    Err(format!(
        "Cannot append ChatGPT Web delta values ({}, {})",
        js_typeof(current),
        js_typeof(incoming)
    ))
}

/// `pointerSegments(pointer)` — pointer as UTF-16 units.
fn pointer_segments(pointer: &[u16]) -> Result<Vec<Vec<u16>>, String> {
    if pointer.is_empty() {
        return Ok(Vec::new());
    }
    if pointer[0] != '/' as u16 {
        return Err(format!(
            "Invalid ChatGPT Web JSON Pointer: {}",
            units_str(pointer)
        ));
    }
    let mut segments = Vec::new();
    let mut cur: Vec<u16> = Vec::new();
    for &u in &pointer[1..] {
        if u == '/' as u16 {
            segments.push(std::mem::take(&mut cur));
        } else {
            cur.push(u);
        }
    }
    segments.push(cur);
    for seg in &mut segments {
        // ~1 → / then ~0 → ~ (RFC 6901 order).
        let mut out = Vec::with_capacity(seg.len());
        let mut i = 0;
        while i < seg.len() {
            if seg[i] == '~' as u16 && i + 1 < seg.len() && seg[i + 1] == '1' as u16 {
                out.push('/' as u16);
                i += 2;
            } else if seg[i] == '~' as u16 && i + 1 < seg.len() && seg[i + 1] == '0' as u16 {
                out.push('~' as u16);
                i += 2;
            } else {
                out.push(seg[i]);
                i += 1;
            }
        }
        *seg = out;
        if is_unsafe_units(seg) {
            return Err(format!("Unsafe JSON Pointer segment: {}", units_str(seg)));
        }
    }
    Ok(segments)
}

/// `arrayIndex(segment, length, allowEnd)` — segment as UTF-16 units.
fn array_index(segment: &[u16], length: usize, allow_end: bool) -> Result<usize, String> {
    if allow_end && segment == [b'-' as u16] {
        return Ok(length);
    }
    let valid = !segment.is_empty()
        && segment
            .iter()
            .all(|&u| (b'0' as u16..=b'9' as u16).contains(&u))
        && (segment.len() == 1 || segment[0] != '0' as u16);
    if !valid {
        return Err(format!(
            "Invalid ChatGPT Web array index: {}",
            units_str(segment)
        ));
    }
    let mut n: u128 = 0;
    for &u in segment {
        n = n * 10 + (u - '0' as u16) as u128;
        if n > 9_007_199_254_740_991 {
            break;
        }
    }
    // Number.isSafeInteger bound.
    if n > 9_007_199_254_740_991 {
        return Err(format!(
            "ChatGPT Web array index is out of bounds: {}",
            units_str(segment)
        ));
    }
    let len_i = length as i128;
    let upper = if allow_end { len_i } else { len_i - 1 };
    if n as i128 > upper {
        return Err(format!(
            "ChatGPT Web array index is out of bounds: {}",
            units_str(segment)
        ));
    }
    Ok(n as usize)
}

/// `requireOperation(value)` → op string units.
fn require_operation(value: &Value) -> Result<Vec<u16>, String> {
    if js_typeof(value) != "string" {
        return Err(format!(
            "Unsupported delta operation: {}",
            js_str_lossy(value)
        ));
    }
    let units = string_units(value).unwrap_or_default();
    const OPS: [&str; 4] = ["add", "append", "patch", "replace"];
    if !OPS.iter().any(|op| units_eq_str(&units, op)) {
        return Err(format!(
            "Unsupported delta operation: {}",
            units_str(&units)
        ));
    }
    Ok(units)
}

fn op_is(op: &[u16], name: &str) -> bool {
    units_eq_str(op, name)
}

/// Mutable descent + leaf apply, mirroring applyAt/applyAtRoot/applyToArray/
/// applyToObject. `document` is the decoder's document slot.
fn apply_at(
    document: &mut Value,
    path: &[u16],
    operation: &[u16],
    value: &Value,
) -> Result<(), String> {
    assert_safe_value(value)?;
    let segments = pointer_segments(path)?;
    if segments.is_empty() {
        // applyAtRoot
        if op_is(operation, "add") || op_is(operation, "replace") {
            *document = value.clone();
            return Ok(());
        }
        if op_is(operation, "append") {
            let new_doc = append_value(document, value)?;
            *document = new_doc;
            return Ok(());
        }
        // patch
        let entries = match value {
            Value::Array(a) => a,
            _ => {
                return Err("ChatGPT Web patch value must be an array".into());
            }
        };
        for entry in entries {
            if !is_record(entry) {
                return Err(
                    "ChatGPT Web patch entry requires an explicit path and operation".into(),
                );
            }
            let p = member_get(entry, &ascii_units("p"));
            let p_units = match p {
                Some(v) if js_typeof(v) == "string" => {
                    string_units(v).unwrap_or_default()
                }
                _ => {
                    return Err(
                        "ChatGPT Web patch entry requires an explicit path and operation".into(),
                    );
                }
            };
            let o = member_get(entry, &ascii_units("o"));
            let op = require_operation(o.unwrap_or(&Value::Null))?;
            let v = member_get(entry, &ascii_units("v"))
                .cloned()
                .unwrap_or_else(js_undefined);
            apply_at(document, &p_units, &op, &v)?;
        }
        return Ok(());
    }

    descend(document, &segments, path, operation, value)
}

#[allow(clippy::too_many_arguments)]
fn descend(
    node: &mut Value,
    segs: &[Vec<u16>],
    path: &[u16],
    operation: &[u16],
    value: &Value,
) -> Result<(), String> {
    if segs.len() == 1 {
        let key = &segs[0];
        return match node {
            Value::Array(arr) => apply_to_array(arr, key, operation, value),
            v if is_record(v) => {
                let obj = v.as_object_mut().unwrap();
                apply_to_object(obj, key, operation, value)
            }
            _ => Err(format!(
                "ChatGPT Web delta path is not mutable: {}",
                units_str(path)
            )),
        };
    }
    let seg = &segs[0];
    match node {
        Value::Array(arr) => {
            // JS `parent[arrayIndex(seg, len, false)]` — arrayIndex errors
            // (invalid index / out of bounds) propagate unchanged.
            let idx = array_index(seg, arr.len(), false)?;
            descend(&mut arr[idx], &segs[1..], path, operation, value)
        }
        v if is_record(v) => {
            let obj = v.as_object_mut().unwrap();
            let found = obj
                .iter()
                .find(|(k, _)| k.encode_utf16().eq(seg.iter().copied()))
                .map(|(k, _)| k.clone());
            match found {
                Some(k) => descend(&mut obj[&k], &segs[1..], path, operation, value),
                None => Err(format!(
                    "ChatGPT Web delta path does not exist: {}",
                    units_str(path)
                )),
            }
        }
        _ => Err(format!(
            "ChatGPT Web delta path does not exist: {}",
            units_str(path)
        )),
    }
}

fn apply_to_array(
    target: &mut Vec<Value>,
    key: &[u16],
    operation: &[u16],
    value: &Value,
) -> Result<(), String> {
    if op_is(operation, "patch") {
        return Err("Nested ChatGPT Web patch is unsupported".into());
    }
    if op_is(operation, "add") {
        let idx = array_index(key, target.len(), true)?;
        target.insert(idx, value.clone());
        return Ok(());
    }
    let idx = array_index(key, target.len(), false)?;
    let new_val = if op_is(operation, "append") {
        append_value(&target[idx], value)?
    } else {
        value.clone()
    };
    target[idx] = new_val;
    Ok(())
}

fn apply_to_object(
    target: &mut Map<String, Value>,
    key: &[u16],
    operation: &[u16],
    value: &Value,
) -> Result<(), String> {
    if op_is(operation, "patch") {
        return Err("Nested ChatGPT Web patch is unsupported".into());
    }
    let existing = target
        .iter()
        .find(|(k, _)| k.encode_utf16().eq(key.iter().copied()))
        .map(|(k, _)| k.clone());
    if !op_is(operation, "add") && existing.is_none() {
        return Err(format!(
            "ChatGPT Web delta target does not exist: {}",
            units_str(key)
        ));
    }
    if op_is(operation, "append") {
        // hasOwn guaranteed for non-add; append on existing key.
        let k = existing.unwrap_or_default();
        let cur = target.get(&k).cloned().unwrap_or_else(js_undefined);
        let nv = append_value(&cur, value)?;
        target.insert(k, nv);
    } else {
        // add/replace → cloneValue; key may be new (lossy for lone surrogates).
        let k = existing.unwrap_or_else(|| units_str(key));
        target.insert(k, value.clone());
    }
    Ok(())
}

/// `applyDelta(value)` on decoder state fields.
fn apply_delta(
    document: &mut Value,
    last_path: &mut Value,
    last_operation: &mut Value,
    value: &Value,
) -> Result<(), String> {
    if !is_record(value) {
        return Err("ChatGPT Web delta payload must be an object".into());
    }
    let p_member = member_get(value, &ascii_units("p"));
    let path_val = match p_member {
        Some(v) => v.clone(),
        None => last_path.clone(),
    };
    let o_member = member_get(value, &ascii_units("o"));
    let op_val = match o_member {
        Some(v) => {
            let units = require_operation(v)?;
            utf16_string(&units)
        }
        None => last_operation.clone(),
    };
    if js_typeof(&path_val) != "string" || op_val.is_null() {
        return Err("ChatGPT Web delta requires a current or inherited path and operation".into());
    }
    let path_units = string_units(&path_val).unwrap_or_default();
    let op_units = string_units(&op_val).unwrap_or_default();
    *last_path = path_val;
    *last_operation = op_val;
    let v = member_get(value, &ascii_units("v"))
        .cloned()
        .unwrap_or_else(js_undefined);
    apply_at(document, &path_units, &op_units, &v)
}

// ---- SSE event parser ------------------------------------------------------------

/// One parsed SSE event from `parseChatGptWebEncodedItem`.
///
/// `json` is `Some` only when the joined `data:` payload is exactly
/// `[DONE]`-free valid JSON per the embedded JS `JSON.parse` engine —
/// matching the original's swallow-on-parse-failure behavior.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SseEvent {
    /// The `event:` field (default `"message"`). Lossy UTF-16 → UTF-8.
    pub event: String,
    /// The joined `data:` lines. Lossy UTF-16 → UTF-8.
    pub data: String,
    /// Parsed `data:` payload, when present and valid JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<Value>,
    /// `data:` was exactly `[DONE]`.
    pub done: bool,
}

/// `parseChatGptWebEncodedItem(encodedItem)` — parse one SSE chunk into
/// events. In JS this threw `TypeError` for non-string input; the typed
/// API takes `&str`, so the function is infallible (see crate docs).
pub fn parse_chatgpt_web_encoded_item(encoded_item: &str) -> Vec<SseEvent> {
    // replace(/\r\n?/g, "\n")
    let raw: Vec<u16> = encoded_item.encode_utf16().collect();
    let mut norm: Vec<u16> = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == '\r' as u16 {
            norm.push('\n' as u16);
            i += if i + 1 < raw.len() && raw[i + 1] == '\n' as u16 {
                2
            } else {
                1
            };
        } else {
            norm.push(raw[i]);
            i += 1;
        }
    }
    // split("\n")
    let mut lines: Vec<Vec<u16>> = vec![Vec::new()];
    for &u in &norm {
        if u == '\n' as u16 {
            lines.push(Vec::new());
        } else {
            lines.last_mut().unwrap().push(u);
        }
    }

    let mut events: Vec<SseEvent> = Vec::new();
    let mut event_name: Vec<u16> = ascii_units("message");
    let mut data_lines: Vec<Vec<u16>> = Vec::new();
    let mut has_data = false;

    fn dispatch(
        event_name: &mut Vec<u16>,
        data_lines: &mut Vec<Vec<u16>>,
        has_data: &mut bool,
        events: &mut Vec<SseEvent>,
    ) {
        if !*has_data {
            *event_name = ascii_units("message");
            data_lines.clear();
        } else {
            let mut data: Vec<u16> = Vec::new();
            for (j, dl) in data_lines.iter().enumerate() {
                if j > 0 {
                    data.push('\n' as u16);
                }
                data.extend(dl.iter().copied());
            }
            let done = units_eq_str(&data, "[DONE]");
            let json = if done { None } else { js_json_parse(&data).ok() };
            events.push(SseEvent {
                event: String::from_utf16_lossy(event_name),
                data: String::from_utf16_lossy(&data),
                json,
                done,
            });
            *event_name = ascii_units("message");
            data_lines.clear();
            *has_data = false;
        }
    }

    for line in &lines {
        if line.is_empty() {
            dispatch(&mut event_name, &mut data_lines, &mut has_data, &mut events);
            continue;
        }
        if line[0] == ':' as u16 {
            continue;
        }
        let colon = line.iter().position(|&u| u == ':' as u16);
        let (field, mut value): (&[u16], Vec<u16>) = match colon {
            Some(c) => (&line[..c], line[c + 1..].to_vec()),
            None => (line, Vec::new()),
        };
        if value.first() == Some(&(' ' as u16)) {
            value.remove(0);
        }
        if units_eq_str(field, "event") {
            event_name = if value.is_empty() {
                ascii_units("message")
            } else {
                value
            };
        } else if units_eq_str(field, "data") {
            data_lines.push(value);
            has_data = true;
        }
    }
    dispatch(&mut event_name, &mut data_lines, &mut has_data, &mut events);
    events
}

// ---- decoder state ----------------------------------------------------------------

/// The result of a successful [`ChatGptWebDeltaDecoder::ingest`].
///
/// On `Err`, the decoder still holds every mutation applied before the
/// failing delta — identical to the JS original, which returns the
/// partially-mutated state next to the error.
#[derive(Debug)]
pub struct Ingested {
    /// All SSE events parsed from the input chunk.
    pub events: Vec<SseEvent>,
    /// At least one `delta` event applied successfully.
    pub changed: bool,
    /// The stream saw a `done` event (`streamDone` in the JS state).
    pub done: bool,
}

/// Stateful decoder for ChatGPT's compact `delta_encoding: v1` document
/// stream — the typed replacement for the JS `ChatGptWebDeltaV1Decoder`
/// class (which kept its state in a serializable wire object).
///
/// State fields mirror the JS `{document,lastPath,lastOperation,
/// streamDone}` object; `last_path`/`last_operation` stay `Value`s because
/// inherited paths can carry `$utf16` string markers.
#[derive(Debug, Default)]
pub struct ChatGptWebDeltaDecoder {
    document: Value,
    last_path: Value,
    last_operation: Value,
    stream_done: bool,
}

impl ChatGptWebDeltaDecoder {
    /// `decoderInit()` — fresh decoder state.
    pub fn new() -> Self {
        Self::default()
    }

    /// `decoderSnapshot(state)` → deep clone of the current document.
    pub fn snapshot(&self) -> Value {
        self.document.clone()
    }

    /// `decoderIngest(state, encodedItem)` — parse one SSE chunk and apply
    /// its `delta`/`delta_encoding` events to the document.
    ///
    /// Errors leave the decoder's partial mutations in place (the JS
    /// original's `{state, error}` channel). The returned [`Ingested`]
    /// carries the parsed events, whether any delta changed the document,
    /// and the stream-done flag.
    pub fn ingest(&mut self, encoded_item: &str) -> Result<Ingested, String> {
        let events = parse_chatgpt_web_encoded_item(encoded_item);
        let mut changed = false;

        for event in &events {
            if event.event == "delta_encoding" {
                // event.json !== "v1" — absent json → undefined ≠ "v1".
                let is_v1 = event.json.as_ref().is_some_and(|v| value_str_eq(v, "v1"));
                if !is_v1 {
                    let shown = event
                        .json
                        .as_ref()
                        .map(js_str_lossy)
                        .unwrap_or_else(|| "undefined".into());
                    return Err(format!("Unsupported ChatGPT Web delta encoding: {shown}"));
                }
                self.document = Value::Null;
                self.last_path = Value::Null;
                self.last_operation = Value::Null;
                self.stream_done = false;
                continue;
            }
            if event.event == "delta" {
                let json = event.json.clone().unwrap_or_else(js_undefined);
                match apply_delta(
                    &mut self.document,
                    &mut self.last_path,
                    &mut self.last_operation,
                    &json,
                ) {
                    Ok(()) => changed = true,
                    Err(e) => return Err(e),
                }
            }
            if event.done {
                self.stream_done = true;
            }
        }

        Ok(Ingested {
            events,
            changed,
            done: self.stream_done,
        })
    }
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
