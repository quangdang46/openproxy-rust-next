//! The Rust port of `open-sse/handlers/videoProviders/`.
//!
//! `index.js` keeps a lookup table `ADAPTERS = { openrouter, vertex }` and
//! `getVideoAdapter(provider)` is `ADAPTERS[provider] || null`. The port
//! reproduces the JS property lookup exactly: `provider` is coerced with
//! ToPropertyKey (objects go through ToPrimitive with string hint, which can
//! throw `TypeError: Cannot convert object to primitive value`), then the key
//! is resolved against the table's own properties AND the inherited
//! `Object.prototype` members (`"constructor"`, `"toString"`, `"__proto__"`,
//! ...), which JS returns as live functions/objects. Functions cross the
//! bridge as `{"$function": name}` markers; `__proto__` yields `Object.prototype`,
//! which serializes as `{}`.
//!
//! The adapter objects themselves are JS values whose methods (`buildRequest`,
//! `transformResponse`) do URL building, JSON parsing and — for vertex —
//! async token refresh; they stay in JS and are represented here only by their
//! serialized shape, matching what the recorder captured.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// Single-key marker object check for the wire markers `index.cjs` defines.
fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    if o.len() == 1 { o.get(key) } else { None }
}

/// JS `ToString`/`ToPrimitive`-string of a value, for property-key coercion and
/// `Array.prototype.join`. `in_join` is true for join elements, where
/// null/undefined become the empty string instead of "null"/"undefined".
/// Returns Err with the JS TypeError message where the original throws.
fn to_string(v: &Value, in_join: bool) -> Result<String, String> {
    match v {
        Value::String(_) => Ok(js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u).to_string())
            .unwrap_or_default()),
        Value::Bool(b) => Ok(if *b { "true" } else { "false" }.to_string()),
        Value::Null => Ok(if in_join {
            String::new()
        } else {
            "null".into()
        }),
        Value::Number(_) => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .ok_or_else(|| "TypeError: Cannot convert object to primitive value".to_string()),
        Value::Array(items) => {
            // Array.prototype.toString -> join(","): null/undefined elements
            // contribute "", everything else is ToString'ed recursively.
            let mut out = String::new();
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if item.is_null() || is_undef(item) {
                    continue;
                }
                out.push_str(&to_string(item, true)?);
            }
            Ok(out)
        }
        Value::Object(o) => {
            // Wire markers first: they stand for real JS values.
            if let Some(inner) = marker(v, "$object") {
                // `$object` escapes a plain object that looked like a marker;
                // it revives to an ordinary object whose marker-shaped keys are
                // literal, so apply the plain-object rule to it directly.
                return match inner {
                    Value::Object(io) if io.contains_key("toString") => {
                        Err("TypeError: Cannot convert object to primitive value".to_string())
                    }
                    _ => Ok("[object Object]".to_string()),
                };
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                // `$utf16` marker: a JS string, possibly with lone surrogates.
                return Ok(String::from_utf16_lossy(&units).to_string());
            }
            if marker(v, "$undefined").is_some() {
                return Ok(if in_join {
                    String::new()
                } else {
                    "undefined".into()
                });
            }
            if let Some(n) = marker(v, "$num").and_then(|m| m.as_str()) {
                let f = match n {
                    "NaN" => f64::NAN,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    "-0" => -0.0,
                    _ => return Err("TypeError: Cannot convert object to primitive value".into()),
                };
                return Ok(js_bridge::js::number_to_string(f));
            }
            if let Some(digits) = marker(v, "$bigint").and_then(|b| b.as_str()) {
                return Ok(digits.to_string());
            }
            if marker(v, "$date").is_some()
                || marker(v, "$bytes").is_some()
                || marker(v, "$buffer").is_some()
                || marker(v, "$map").is_some()
                || marker(v, "$set").is_some()
            {
                // Date/TypedArray/Map/Set ToPrimitive yields a string that can
                // never equal an ADAPTERS key; the lookup below returns null.
                return Ok("\u{0}unmatched-marker\u{0}".to_string());
            }
            // OrdinaryToPrimitive with string hint tries `toString` then
            // `valueOf`. JSON objects have no callable own properties: an own
            // `toString` shadows Object.prototype.toString (non-callable), and
            // the inherited valueOf returns the object itself — neither yields
            // a primitive, so JS throws. Without an own `toString`, the
            // inherited one produces "[object Object]".
            if o.contains_key("toString") {
                return Err("TypeError: Cannot convert object to primitive value".to_string());
            }
            Ok("[object Object]".to_string())
        }
    }
}

/// `ToPropertyKey(provider)`: strings pass through, everything else is
/// ToString'ed. The result can never be a Symbol here.
fn to_property_key(v: &Value) -> Result<String, String> {
    to_string(v, false)
}

fn func_marker(name: &str) -> Value {
    json!({ "$function": name })
}

/// `ADAPTERS[key] || null`, including the inherited `Object.prototype` members
/// a plain object literal exposes (`"constructor"`, `"__proto__"`, ...).
fn lookup(key: &str) -> Value {
    match key {
        "openrouter" => json!({ "buildRequest": func_marker("buildRequest") }),
        "vertex" => json!({
            "buildRequest": func_marker("buildRequest"),
            "transformResponse": func_marker("fromVertexOperation"),
        }),
        // Object.prototype own properties reachable through ADAPTERS.
        "constructor" => func_marker("Object"),
        "__proto__" => json!({}), // Object.prototype serializes to {}
        "hasOwnProperty" => func_marker("hasOwnProperty"),
        "isPrototypeOf" => func_marker("isPrototypeOf"),
        "propertyIsEnumerable" => func_marker("propertyIsEnumerable"),
        "toLocaleString" => func_marker("toLocaleString"),
        "toString" => func_marker("toString"),
        "valueOf" => func_marker("valueOf"),
        "__defineGetter__" => func_marker("__defineGetter__"),
        "__defineSetter__" => func_marker("__defineSetter__"),
        "__lookupGetter__" => func_marker("__lookupGetter__"),
        "__lookupSetter__" => func_marker("__lookupSetter__"),
        _ => Value::Null,
    }
}

/// Port of `getVideoAdapter` (`open-sse/handlers/videoProviders/index.js:11`).
pub fn get_video_adapter(provider: Value) -> Result<Value, String> {
    let key = to_property_key(&provider)?;
    Ok(lookup(&key))
}
