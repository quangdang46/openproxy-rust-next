//! The Rust port of `open-sse/handlers/ttsProviders/`.
//!
//! Ported: `parseModelVoice` (`_base.js:30`), `getTtsAdapter` (`index.js:29`)
//! and `fetchGeminiVoices` (`gemini.js:126`, a pure `PREBUILT_VOICES` map —
//! no network despite the name). Everything else needs `fetch`, `Response`
//! objects, `node:buffer`, dynamic `import()` or host processes and stays in
//! JS — see `rust-anything.json` `js_only`.
//!
//! Adapter objects carry function properties, which cannot cross the JSON
//! wire as callable values; the recorder serializes them as
//! `{"$function": "<name>"}` markers, so the port returns the same marker
//! shape (same convention as `embedding-providers`).

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

// ---- JS value helpers --------------------------------------------------------

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// JS truthiness (`ToBoolean`).
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(_) => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        Value::Array(_) => true,
        Value::Object(o) => {
            if let Some(x) = o.get("$num") {
                return !matches!(x.as_str(), Some("NaN") | Some("-0"));
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            true
        }
    }
}

/// `ToString` for template literals / `+` concatenation: primitives, arrays
/// (join with `,`, null/undefined elements → empty) and plain objects
/// (`"[object Object]"`). String values may arrive as `{"$utf16": [...]}`.
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".into();
    }
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                js_bridge::js::number_to_string(f)
            } else {
                "NaN".into()
            }
        }
        Value::String(_) => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || is_undef(item) {
                    String::new()
                } else {
                    js_to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            // Wire markers that stand in for primitives.
            if o.len() == 1 {
                if let Some(x) = o.get("$num") {
                    return match x.as_str() {
                        Some("NaN") => "NaN".into(),
                        Some("Infinity") => "Infinity".into(),
                        Some("-Infinity") => "-Infinity".into(),
                        Some("-0") => "0".into(),
                        _ => x.as_str().unwrap_or("").to_string(),
                    };
                }
                if o.contains_key("$bigint") {
                    return o["$bigint"].as_str().unwrap_or("").to_string();
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".into() // recorded-literal: V8 Object.prototype.toString output for plain objects — engine constant
        }
    }
}

/// The UTF-16 code units when `v` is a JS string (plain or `$utf16` marker).
fn string_units(v: &Value) -> Option<Vec<u16>> {
    js_bridge::js::string_units(v)
}

/// `a === b` (strict equality) for JSON-carried values. Objects and arrays
/// are only `===` to themselves, which cannot happen across the wire, so
/// they never match.
fn strict_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        _ => {
            let au = string_units(a);
            let bu = string_units(b);
            match (au, bu) {
                (Some(x), Some(y)) => x == y,
                _ => {
                    // Numbers: plain JSON numbers and `$num` markers.
                    let an = js_bridge::js::as_number(a);
                    let bn = js_bridge::js::as_number(b);
                    match (an, bn) {
                        (Some(x), Some(y)) => x == y, // NaN !== NaN, -0 === 0: f64 == gives both
                        _ => is_undef(a) && is_undef(b),
                    }
                }
            }
        }
    }
}

/// `x.length` as a JS value: strings → UTF-16 length, arrays → length,
/// objects → own `length` property (or `undefined`), primitives →
/// `undefined`. Returns the raw property value; the caller applies `+ 1`.
fn length_prop(v: &Value) -> Value {
    if let Some(u) = string_units(v) {
        return json!(u.len() as u64);
    }
    match v {
        Value::Array(items) => json!(items.len() as u64),
        Value::Object(o) => {
            if o.len() == 1 {
                // `$bytes`/`$buffer` are Uint8Array/Buffer — `.length` is the
                // element count. Other single-key markers are primitives
                // (number, bigint, Date, Map, Set, undefined) with no
                // `length` → `undefined`.
                if let Some(arr) = o
                    .get("$bytes")
                    .or_else(|| o.get("$buffer"))
                    .and_then(Value::as_array)
                {
                    return json!(arr.len() as u64);
                }
                if o.keys().next().is_some_and(|k| {
                    [
                        "$undefined",
                        "$num",
                        "$bigint",
                        "$date",
                        "$map",
                        "$set",
                        "$object",
                    ]
                    .contains(&k.as_str())
                }) {
                    return js_bridge::js::undefined();
                }
            }
            o.get("length")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined)
        }
        _ => js_bridge::js::undefined(),
    }
}

/// JS `ToNumber` for the values `length` properties and `+` operands take.
fn to_number(v: &Value) -> f64 {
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
        Value::String(_) => js_string_to_number(&js_to_string(v)),
        Value::Array(items) => {
            // ToPrimitive(array) → join(",") → ToNumber.
            let joined = items
                .iter()
                .map(|item| {
                    if item.is_null() || is_undef(item) {
                        String::new()
                    } else {
                        js_to_string(item)
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            js_string_to_number(&joined)
        }
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(u) = js_bridge::js::string_units(v) {
                    return js_string_to_number(&String::from_utf16_lossy(&u));
                }
                if let Some(x) = js_bridge::js::as_number(v) {
                    return x;
                }
            }
            f64::NAN // "[object Object]" → NaN
        }
    }
}

/// `Number(string)` / `parseFloat`-ish JS string→number: trims whitespace,
/// handles `Infinity`, decimal/exponent and hex. Empty → 0, junk → NaN.
fn js_string_to_number(s: &str) -> f64 {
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
    // JS numeric grammar prefix parse: longest valid prefix wins.
    let bytes = t.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    if i + 1 < bytes.len() && bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
        let start = i + 2;
        let mut j = start;
        while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
            j += 1;
        }
        if j == start {
            return f64::NAN;
        }
        return i64::from_str_radix(&t[start..j], 16)
            .map(|v| {
                if t.starts_with('-') {
                    -(v as f64)
                } else {
                    v as f64
                }
            })
            .unwrap_or(f64::NAN);
    }
    let mut seen_digit = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        seen_digit = true;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            seen_digit = true;
        }
    }
    if !seen_digit {
        return f64::NAN;
    }
    let end = if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_start { j } else { i }
    } else {
        i
    };
    t[..end].parse::<f64>().unwrap_or(f64::NAN)
}

/// JS `a + b`: ToPrimitive both, string concat if either is a string, else
/// numeric add. JSON values have no Symbol/bigint-mixing concerns here.
fn js_add(a: &Value, b: &Value) -> Result<Value, String> {
    let pa = to_primitive(a);
    let pb = to_primitive(b);
    let a_is_str = matches!(pa, Value::String(_)) || string_units(&pa).is_some();
    let b_is_str = matches!(pb, Value::String(_)) || string_units(&pb).is_some();
    if a_is_str || b_is_str {
        return Ok(json!(js_to_string(&pa) + &js_to_string(&pb)));
    }
    let x = to_number(&pa);
    let y = to_number(&pb);
    Ok(js_bridge::js::number(x + y))
}

/// ToPrimitive(hint default) for JSON values: arrays join to a string,
/// plain objects give `"[object Object]"`; wire markers and primitives stay.
fn to_primitive(v: &Value) -> Value {
    match v {
        Value::Array(_) => Value::String(js_to_string(v)),
        Value::Object(_) if !is_marker(v) => Value::String(js_to_string(v)),
        _ => v.clone(),
    }
}

/// Single-key wire marker objects (`$num`, `$utf16`, `$bigint`, ...).
fn is_marker(v: &Value) -> bool {
    matches!(v, Value::Object(o) if o.len() == 1
        && ["$undefined", "$utf16", "$num", "$bigint", "$date", "$bytes", "$buffer", "$map", "$set", "$object"]
            .contains(&o.keys().next().map(String::as_str).unwrap_or("")))
}

/// `String.prototype.slice(start)` / `Array.prototype.slice(start)` argument:
/// ToIntegerOrInfinity, negatives count from the end, clamped.
fn slice_start_arg(v: &Value, len: usize) -> usize {
    let n = match v {
        Value::Number(x) => x.as_f64().unwrap_or(f64::NAN),
        Value::String(_) => js_string_to_number(&js_to_string(v)),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Null => 0.0,
        Value::Array(items) => {
            // ToNumber(array) → join → parse; then ToInteger.
            let joined = items
                .iter()
                .map(|item| {
                    if item.is_null() || is_undef(item) {
                        String::new()
                    } else {
                        js_to_string(item)
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            js_string_to_number(&joined)
        }
        Value::Object(_) => {
            if let Some(u) = js_bridge::js::string_units(v) {
                js_string_to_number(&String::from_utf16_lossy(&u))
            } else {
                f64::NAN
            }
        }
    };
    if n.is_nan() {
        return 0;
    }
    let n = n.trunc();
    let idx = if n < 0.0 {
        (len as f64 + n).max(0.0)
    } else {
        n.min(len as f64)
    };
    idx as usize
}

/// `model.slice(start)` on a JS string, in UTF-16 code units; the result
/// keeps lone surrogates via the `$utf16` marker when needed.
fn string_slice_from(units: &[u16], start: usize) -> Value {
    let s = start.min(units.len());
    js_bridge::js::utf16_string(&units[s..])
}

/// `model.slice(0, idx)` / `model.slice(idx + 1)` on a JS array: plain
/// element slices.
fn array_slice(items: &[Value], start: usize, end: Option<usize>) -> Value {
    let n = items.len();
    let s = start.min(n);
    let e = end.unwrap_or(n).min(n).max(s);
    Value::Array(items[s..e].to_vec())
}

// ---- getTtsAdapter lookup table ----------------------------------------------

/// `SPECIAL_ADAPTERS` own keys (`index.js:17-28`). All adapters expose a
/// `synthesize` method; google-tts / edge-tts / local-device also carry
/// `noAuth: true` first, in literal order.
fn adapter_value(provider_key: &str) -> Option<Value> {
    let synthesize = || json!({ "$function": "synthesize" });
    match provider_key {
        "google-tts" | "edge-tts" | "local-device" => {
            let mut o = Map::new();
            o.insert("noAuth".into(), json!(true));
            o.insert("synthesize".into(), synthesize());
            Some(Value::Object(o))
        }
        "elevenlabs" | "openai" | "openrouter" | "gemini" | "xiaomi-mimo" | "selfhosted-tts"
        | "ollama-local" => {
            let mut o = Map::new();
            o.insert("synthesize".into(), synthesize());
            Some(Value::Object(o))
        }
        _ => None,
    }
}

/// `Object.prototype` members reachable through `SPECIAL_ADAPTERS[provider]`
/// when the key is not an own property — same table as embedding-providers.
// V8 `Object.prototype` member names and their recorded `$function` names —
// engine constants the JS engine provides; the source never spells them out.
const OBJ_PROTO_MEMBERS: &str = "constructor=Object,toString=toString,toLocaleString=toLocaleString,valueOf=valueOf,hasOwnProperty=hasOwnProperty,isPrototypeOf=isPrototypeOf,propertyIsEnumerable=propertyIsEnumerable,__defineGetter__=__defineGetter__,__defineSetter__=__defineSetter__,__lookupGetter__=__lookupGetter__,__lookupSetter__=__lookupSetter__"; // recorded-literal: V8 Object.prototype member names — engine constants

fn proto_member(key: &str) -> Option<&'static str> {
    OBJ_PROTO_MEMBERS.split(',').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// Read an own data property off a plain JSON object; absent → `undefined`.
fn own_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

/// `ToPropertyKey(provider)` for the `SPECIAL_ADAPTERS[provider]` lookup.
fn to_property_key(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".into();
    }
    match v {
        Value::String(_) => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        _ => js_to_string(v),
    }
}

// ---- parseModelVoice internals ------------------------------------------------

/// The JS values `defaultModel` / `defaultVoice` take: `Option<String>` where
/// `None` is JS `undefined`, which the `= ""` default turns into `""`.
fn default_arg(v: &Option<String>) -> Value {
    Value::String(v.clone().unwrap_or_default())
}

/// One element of `knownModels` after `.map((m) => m.id || m)`.
fn map_element(m: &Value) -> Result<Value, String> {
    // `m.id` — property access. null/undefined throw; primitives box to
    // `undefined`; strings/arrays have no own `id`; objects use own `id`.
    match m {
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'id')".into());
        }
        Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => {
            return Err("TypeError: Cannot read properties of undefined (reading 'id')".into());
        }
        Value::Object(_) if !is_marker(m) => {
            if let Some(id) = own_prop(m, "id") {
                return Ok(if js_truthy(id) { id.clone() } else { m.clone() });
            }
            return Ok(m.clone());
        }
        _ => {}
    }
    // Strings (incl. $utf16), numbers, bools, arrays, marker primitives:
    // `.id` is `undefined`, so `m.id || m` is `m`.
    Ok(m.clone())
}

/// `knownModels.map(...).filter(Boolean)` then the descending-length sort.
/// Returns the sorted elements; length subtleties (`NaN` comparator → 0)
/// follow `js::sort`.
fn known_sorted(known_models: &Value) -> Result<Vec<Value>, String> {
    let items: Vec<Value> = match known_models {
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'map')".into());
        }
        Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => Vec::new(),
        Value::Array(items) => items.clone(),
        _ => {
            return Err("TypeError: knownModels.map is not a function".into());
        }
    };
    let mut mapped: Vec<Value> = Vec::with_capacity(items.len());
    for m in &items {
        let v = map_element(m)?;
        if js_truthy(&v) {
            mapped.push(v);
        }
    }
    // `.sort((a, b) => b.length - a.length)` — lengths hoisted; `undefined`
    // lengths make the subtraction NaN, which V8's SortCompare treats as +0.
    let mut keyed: Vec<(Value, f64)> = mapped
        .into_iter()
        .map(|v| {
            let len = to_number(&length_prop(&v));
            (v, len)
        })
        .collect();
    js_bridge::js::sort(&mut keyed, |a, b| {
        let d = b.1 - a.1;
        if d.is_nan() { 0.0 } else { d }
    });
    Ok(keyed.into_iter().map(|(v, _)| v).collect())
}

/// UTF-16 units of `` `${id}/` `` for the `startsWith` test.
fn prefix_units(id: &Value) -> Vec<u16> {
    let mut u = if let Some(units) = string_units(id) {
        units
    } else {
        js_to_string(id).encode_utf16().collect()
    };
    u.push(0x2F); // '/'
    u
}

// ---- exported ports ------------------------------------------------------------

/// Port of `parseModelVoice` (`open-sse/handlers/ttsProviders/_base.js:30`).
///
/// `model` may be any JSON value: falsy → `{modelId: defaultModel,
/// voiceId: defaultVoice}` verbatim; truthy strings go through the
/// known-model prefix match, then `lastIndexOf("/")`; arrays reach
/// `Array.prototype.lastIndexOf`/`slice` (element-wise `/` search and
/// element slices); other truthy non-strings throw the V8 TypeErrors the
/// recorder captured.
pub fn parse_model_voice(
    model: serde_json::Value,
    default_model: Option<String>,
    default_voice: Option<String>,
    known_models: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let default_model_v = default_arg(&default_model);
    let default_voice_v = default_arg(&default_voice);

    if !js_truthy(&model) {
        return Ok(json!({ "modelId": default_model_v, "voiceId": default_voice_v }));
    }

    // `knownModels = []` default applies to `undefined` (the `$undefined`
    // marker); `null` reaches `.map` and throws. The parameter is a plain
    // `Value` (not `Option`) precisely so `null` stays distinguishable.
    let known = if is_undef(&known_models) {
        Vec::new()
    } else {
        known_sorted(&known_models)?
    };

    let model_units = string_units(&model);
    for id in &known {
        if strict_eq(&model, id) {
            return Ok(json!({ "modelId": id, "voiceId": default_voice_v }));
        }
        let Some(units) = &model_units else {
            return Err("TypeError: model.startsWith is not a function".into());
        };
        let prefix = prefix_units(id);
        if units.len() >= prefix.len() && units[..prefix.len()] == prefix[..] {
            // `model.slice(id.length + 1)` — UTF-16 units.
            let start_v = js_add(&length_prop(id), &json!(1))?;
            let start = slice_start_arg(&start_v, units.len());
            return Ok(json!({
                "modelId": id,
                "voiceId": string_slice_from(units, start),
            }));
        }
    }

    // `model.lastIndexOf("/")` — a string (plain or `$utf16`) searches UTF-16
    // units for the character; an array searches elements for strict-equal
    // `"/"`; anything else has no `lastIndexOf` and throws.
    let idx: Option<usize> = if let Some(u) = &model_units {
        js_bridge::utf16::last_index_of(u, &[0x2F])
    } else {
        match &model {
            Value::Array(items) => items.iter().rposition(|item| strict_eq(item, &json!("/"))),
            _ => return Err("TypeError: model.lastIndexOf is not a function".into()),
        }
    };

    if let Some(i) = idx
        && i > 0
    {
        match &model {
            Value::Array(items) => {
                return Ok(json!({
                    "modelId": array_slice(items, 0, Some(i)),
                    "voiceId": array_slice(items, i + 1, None),
                }));
            }
            _ => {
                let units = model_units.clone().unwrap_or_default();
                return Ok(json!({
                    "modelId": string_slice_from(&units[..i.min(units.len())], 0),
                    "voiceId": string_slice_from(&units, i + 1),
                }));
            }
        }
    }

    // `{ modelId: defaultModel || model, voiceId: defaultVoice || model }`
    let pick = |default: &Value| {
        if js_truthy(default) {
            default.clone()
        } else {
            model.clone()
        }
    };
    Ok(json!({
        "modelId": pick(&default_model_v),
        "voiceId": pick(&default_voice_v),
    }))
}

/// Port of `getTtsAdapter` (`open-sse/handlers/ttsProviders/index.js:29`).
///
/// `SPECIAL_ADAPTERS[provider] || null` — own keys return the adapter
/// object (methods as `$function` markers); `Object.prototype` members
/// (`toString`, `constructor`, …) return through the prototype chain;
/// `__proto__` returns `Object.prototype` (`{}`); everything else `null`.
pub fn get_tts_adapter(provider: serde_json::Value) -> Result<serde_json::Value, String> {
    let key = to_property_key(&provider);
    if let Some(adapter) = adapter_value(&key) {
        return Ok(adapter);
    }
    if key == "__proto__" {
        // recorded-literal: JS prototype accessor name — engine constant
        // `SPECIAL_ADAPTERS["__proto__"]` → Object.prototype → serializes `{}`.
        return Ok(json!({}));
    }
    if let Some(name) = proto_member(&key) {
        return Ok(json!({ "$function": name }));
    }
    Ok(Value::Null)
}

/// Port of `fetchGeminiVoices` (`open-sse/handlers/ttsProviders/gemini.js:126`).
///
/// Despite the name this is pure: it maps the module-local `PREBUILT_VOICES`
/// table (gemini.js:92-125) to `{ voice_id, name, labels }` — no fetch.
pub async fn fetch_gemini_voices() -> Result<serde_json::Value, String> {
    // (id, lang, gender) — verbatim from PREBUILT_VOICES, gemini.js:93-124.
    const VOICES: &[(&str, &str, &str)] = &[
        ("Zephyr", "en", "Female"),
        ("Puck", "en", "Male"),
        ("Charon", "en", "Male"),
        ("Kore", "en", "Female"),
        ("Fenrir", "en", "Male"),
        ("Leda", "en", "Female"),
        ("Orus", "en", "Male"),
        ("Aoede", "en", "Female"),
        ("Callirrhoe", "en", "Female"),
        ("Autonoe", "en", "Female"),
        ("Enceladus", "en", "Male"),
        ("Iapetus", "en", "Male"),
        ("Umbriel", "en", "Male"),
        ("Algieba", "en", "Male"),
        ("Despina", "en", "Female"),
        ("Erinome", "en", "Female"),
        ("Algenib", "en", "Male"),
        ("Rasalgethi", "en", "Male"),
        ("Laomedeia", "en", "Female"),
        ("Achernar", "en", "Female"),
        ("Alnilam", "en", "Male"),
        ("Schedar", "en", "Male"),
        ("Gacrux", "en", "Female"),
        ("Pulcherrima", "en", "Female"),
        ("Achird", "en", "Male"),
        ("Zubenelgenubi", "en", "Male"),
        ("Vindemiatrix", "en", "Female"),
        ("Sadachbia", "en", "Male"),
        ("Sadaltager", "en", "Male"),
        ("Sulafat", "en", "Female"),
    ];
    let out: Vec<Value> = VOICES
        .iter()
        .map(|(id, lang, gender)| {
            json!({
                "voice_id": id,
                "name": id,
                "labels": { "language": lang, "gender": gender },
            })
        })
        .collect();
    Ok(Value::Array(out))
}
