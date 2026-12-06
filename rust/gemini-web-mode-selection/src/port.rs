//! Port of `open-sse/executors/gemini-web/modeSelection.js` — the two pure
//! exports (`resolveGeminiModelMode`, `describeModeSelectionFailure`).
//! Page-bound selectors (`selectGeminiUiMode`, `selectGeminiModel`,
//! `selectGeminiExtendedThinking`) stay JS.
//!
//! Fidelity notes:
//! - `GEMINI_WEB_MODEL_MODES[modelId]` / `REASON_DETAIL[reason]` are plain
//!   bracket lookups on object literals — they walk the prototype chain, so
//!   keys like `"toString"`, `"constructor"`, `"__proto__"` resolve to
//!   `Object.prototype` members, not `undefined`. Those members cross the
//!   wire as `$aliasproto` markers (revived by index.cjs) or are
//!   stringified inline for `describeModeSelectionFailure`.
//! - Descriptor `expectedIndicatorPattern` is a JS RegExp — emitted as a
//!   `$regexp` marker revived to a real `RegExp` (JSON.stringify of a RegExp
//!   is `{}`, matching the recorded original output).
//! - `${controlLabel}` / `${detail}` are template-literal ToString — full
//!   JS coercion incl. Buffer UTF-8 decode and Uint8Array byte-join.

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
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
    match js_typeof(v) {
        "undefined" => false,
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v)
            .map(|n| n != 0.0 && !n.is_nan())
            .unwrap_or(false),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s != "0")
            .unwrap_or(false),
        "string" => !js_bridge::js::string_units(v).unwrap_or_default().is_empty(),
        "object" => !v.is_null(),
        _ => true,
    }
}

fn js_to_number(v: &Value) -> Result<f64, String> {
    match js_typeof(v) {
        "number" => Ok(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            1.0
        } else {
            0.0
        }),
        "string" => Ok(js_str_to_number(
            &js_bridge::js::string_units(v).unwrap_or_default(),
        )),
        "undefined" => Ok(f64::NAN),
        "bigint" => Err("TypeError: Cannot convert a BigInt value to a number".into()),
        "object" => {
            if v.is_null() {
                Ok(0.0)
            } else if let Some(u) = js_bridge::js::string_units(v) {
                Ok(js_str_to_number(&u))
            } else if marker(v, "$bigint").is_some() {
                Err("TypeError: Cannot convert a BigInt value to a number".into())
            } else {
                Ok(f64::NAN)
            }
        }
        _ => Ok(f64::NAN),
    }
}

fn is_js_ws(u: u16) -> bool {
    matches!(u,
        0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A
        | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

fn js_str_to_number(units: &[u16]) -> f64 {
    let mut a = 0;
    let mut b = units.len();
    while a < b && is_js_ws(units[a]) {
        a += 1;
    }
    while b > a && is_js_ws(units[b - 1]) {
        b -= 1;
    }
    let s = String::from_utf16_lossy(&units[a..b]);
    if s.is_empty() {
        return 0.0;
    }
    if s == "Infinity" || s == "+Infinity" {
        return f64::INFINITY;
    }
    if s == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    s.parse::<f64>().unwrap_or(f64::NAN)
}

/// OrdinaryToPrimitive(hint string) → ToString for plain wire objects.
/// Wire objects never carry callables, so any own `toString`/`valueOf`
/// data member (incl. the `$undefined` marker) is non-callable and skipped;
/// with no own `toString`, the inherited `Object.prototype.toString` yields
/// "[object Object]". If `toString` is unusable, inherited `valueOf` returns
/// the object itself (not primitive) → V8 TypeError.
fn to_primitive_string(v: &Value) -> Result<String, String> {
    if let Some(o) = v.as_object() {
        for key in ["toString", "valueOf"] {
            match o.get(key) {
                // Own member present (any data value or $undefined) →
                // non-callable → OrdinaryToPrimitive moves on.
                Some(_) => continue,
                None if key == "toString" => return Ok("[object Object]".into()),
                None => {} // valueOf → returns `this` → not primitive → TypeError
            }
        }
    }
    Err("TypeError: Cannot convert object to primitive value".into())
}

/// JS ToString for template literals / `${x}` interpolation, as UTF-16 units
/// so lone surrogates survive (the result may embed in a `$utf16` string).
fn template_units(v: &Value) -> Result<Vec<u16>, String> {
    let ascii = |s: &str| -> Vec<u16> { s.encode_utf16().collect() };
    Ok(match js_typeof(v) {
        "string" => js_bridge::js::string_units(v).unwrap_or_default(),
        "number" => ascii(
            &js_bridge::js::as_number(v)
                .map(js_bridge::js::number_to_string)
                .unwrap_or_default(),
        ),
        "boolean" => ascii(if matches!(v, Value::Bool(true)) {
            "true"
        } else {
            "false"
        }),
        "undefined" => ascii("undefined"),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .encode_utf16()
            .collect(),
        "object" => {
            if v.is_null() {
                ascii("null")
            } else if marker(v, "$buffer").is_some() {
                // Buffer.prototype.toString() → UTF-8 decode.
                let data = marker(v, "$buffer")
                    .and_then(|m| m.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                let n = js_to_number(x).unwrap_or(f64::NAN);
                                if n.is_finite() {
                                    n.trunc().rem_euclid(256.0) as u8
                                } else {
                                    0
                                }
                            })
                            .collect::<Vec<u8>>()
                    })
                    .unwrap_or_default();
                String::from_utf8_lossy(&data).encode_utf16().collect()
            } else if marker(v, "$bytes").is_some() {
                // Uint8Array.prototype.toString → join(",") of coerced bytes.
                marker(v, "$bytes")
                    .and_then(|m| m.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                let n = js_to_number(x).unwrap_or(f64::NAN);
                                if n.is_finite() {
                                    (n.trunc().rem_euclid(256.0)) as u8
                                } else {
                                    0
                                }
                            })
                            .map(|b| b.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .unwrap_or_default()
                    .encode_utf16()
                    .collect()
            } else if marker(v, "$date").is_some() {
                // "Invalid Date" is deterministic; valid dates need the
                // tz-bound local format — approximated with the ISO payload
                // (unreachable: controlLabel is always a model-id string).
                if marker(v, "$date").and_then(|d| d.as_str()) == Some("Invalid") {
                    ascii("Invalid Date")
                } else {
                    marker(v, "$date")
                        .and_then(|d| d.as_str())
                        .unwrap_or_default()
                        .encode_utf16()
                        .collect()
                }
            } else if marker(v, "$map").is_some() {
                ascii("[object Map]")
            } else if marker(v, "$set").is_some() {
                ascii("[object Set]")
            } else if let Value::Array(items) = v {
                // Array.prototype.toString → join(",") preserving units.
                let mut out = Vec::new();
                for (i, x) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(44);
                    }
                    if !(x.is_null() || is_undef(x)) {
                        out.extend(template_units(x)?);
                    }
                }
                out
            } else {
                to_primitive_string(v).map(|s| ascii(&s))?
            }
        }
        _ => Vec::new(),
    })
}

/// Lossy String view of `template_units` — used only where the result feeds a
/// property-key lookup (non-matching keys behave identically).
fn template_string(v: &Value) -> Result<String, String> {
    Ok(String::from_utf16_lossy(&template_units(v)?))
}

/// JS ToPropertyKey for `obj[key]` bracket access (hint-string ToPrimitive).
fn prop_key(v: &Value) -> Result<String, String> {
    Ok(match js_typeof(v) {
        "string" => String::from_utf16_lossy(&js_bridge::js::string_units(v).unwrap_or_default()),
        "number" => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                "true".into()
            } else {
                "false".into()
            }
        }
        "undefined" => "undefined".into(),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string(),
        "object" => {
            if v.is_null() {
                "null".into()
            } else if marker(v, "$date").is_some() {
                if marker(v, "$date").and_then(|d| d.as_str()) == Some("Invalid") {
                    "Invalid Date".into()
                } else {
                    marker(v, "$date")
                        .and_then(|d| d.as_str())
                        .unwrap_or_default()
                        .to_string()
                }
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                template_string(v)?
            } else if let Value::Array(items) = v {
                let mut parts = Vec::with_capacity(items.len());
                for x in items {
                    parts.push(if x.is_null() || is_undef(x) {
                        String::new()
                    } else {
                        template_string(x)?
                    });
                }
                parts.join(",")
            } else {
                to_primitive_string(v)?
            }
        }
        _ => String::new(),
    })
}

// ---- Object.prototype members reachable via bracket lookup -----------------

/// Own property names of `Object.prototype` (V8 order irrelevant — lookup is
/// by exact key). `__proto__` is an accessor returning `Object.prototype`.
const PROTO_FNS: &[&str] = &[
    "constructor",
    "__defineGetter__",
    "__defineSetter__",
    "hasOwnProperty",
    "__lookupGetter__",
    "__lookupSetter__",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toString",
    "valueOf",
    "toLocaleString",
];

fn proto_member(key: &str) -> Option<&'static str> {
    if key == "__proto__" {
        Some("__proto__")
    } else {
        PROTO_FNS.iter().copied().find(|n| *n == key)
    }
}

/// `String(fn)` for a native Object.prototype method (V8 format).
fn proto_fn_source(name: &str) -> String {
    let fname = if name == "constructor" {
        "Object"
    } else {
        name
    };
    format!("function {fname}() {{ [native code] }}")
}

fn aliasproto_marker(name: &str) -> Value {
    let mut o = Map::new();
    o.insert("$aliasproto".into(), Value::String(name.to_string()));
    Value::Object(o)
}

fn regexp_marker(source: &str, flags: &str) -> Value {
    let mut inner = Map::new();
    inner.insert("source".into(), Value::String(source.into()));
    inner.insert("flags".into(), Value::String(flags.into()));
    let mut o = Map::new();
    o.insert("$regexp".into(), Value::Object(inner));
    Value::Object(o)
}

// ---- GEMINI_WEB_MODEL_MODES -----------------------------------------------

fn descriptor(id: &str, is_default: bool, rest: &[(&str, Value)]) -> Value {
    let mut o = Map::new();
    o.insert("id".into(), Value::String(id.into()));
    o.insert("isDefault".into(), Value::Bool(is_default));
    for (k, v) in rest {
        o.insert((*k).into(), v.clone());
    }
    Value::Object(o)
}

fn model_descriptor(key: &str) -> Option<Value> {
    const TOGGLE_FLASH: &str = "[data-test-id=\"bard-mode-menu-button\"], button[aria-haspopup=\"menu\"][aria-label*=\"model\" i]";
    const INDICATOR_FLASH: &str = "[data-test-id=\"bard-mode-menu-button\"] .mode-title, [data-test-id=\"bard-mode-menu-button\"]";
    match key {
        "gemini-3.1-pro" => Some(descriptor("gemini-3.1-pro", true, &[])),
        "gemini-3.7-flash" => Some(descriptor(
            "gemini-3.7-flash",
            false,
            &[
                ("toggleSelector", Value::String(TOGGLE_FLASH.into())),
                (
                    "activeIndicatorSelector",
                    Value::String(INDICATOR_FLASH.into()),
                ),
                (
                    "expectedIndicatorPattern",
                    regexp_marker("\\bflash\\b(?!.*\\blite\\b)", "i"),
                ),
            ],
        )),
        "gemini-3.1-flash-lite" => Some(descriptor(
            "gemini-3.1-flash-lite",
            false,
            &[
                ("toggleSelector", Value::String(TOGGLE_FLASH.into())),
                (
                    "activeIndicatorSelector",
                    Value::String(INDICATOR_FLASH.into()),
                ),
                (
                    "expectedIndicatorPattern",
                    regexp_marker("flash.*\\blite\\b", "i"),
                ),
            ],
        )),
        _ => None,
    }
}

/// `resolveGeminiModelMode(modelId)` — `GEMINI_WEB_MODEL_MODES[modelId] ?? null`.
pub fn resolve_gemini_model_mode(model_id: &Value) -> Result<Value, String> {
    let key = prop_key(model_id)?;
    if let Some(d) = model_descriptor(&key) {
        return Ok(d);
    }
    Ok(match proto_member(&key) {
        Some(name) => aliasproto_marker(name),
        None => Value::Null,
    })
}

// ---- describeModeSelectionFailure ------------------------------------------

const REASON_FALLBACK: &str = "the switch could not be verified";

/// `REASON_DETAIL[reason]` — own keys map to fixed strings; prototype members
/// resolve to functions / `Object.prototype` exactly like the JS lookup.
fn reason_detail(reason: &Value) -> Result<Option<String>, String> {
    let key = prop_key(reason)?;
    Ok(match key.as_str() {
        "unknown_model" => Some("it is not one of the advertised, selectable gweb models".into()),
        "control_not_found" => {
            Some("the Gemini UI control used to switch modes was not found".into())
        }
        "indicator_not_found" => {
            Some("the active-mode indicator used to confirm the switch was not found".into())
        }
        "indicator_mismatch" => {
            Some("the active-mode indicator did not confirm the switch after attempting it".into())
        }
        _ => match proto_member(&key) {
            Some("__proto__") => Some("[object Object]".into()),
            Some(name) => Some(proto_fn_source(name)),
            None => None,
        },
    })
}

/// `describeModeSelectionFailure(controlLabel, reason)`.
pub fn describe_mode_selection_failure(
    control_label: &Value,
    reason: &Value,
) -> Result<Value, String> {
    // `(reason && REASON_DETAIL[reason]) || "the switch could not be verified"`
    let detail = if js_truthy(reason) {
        reason_detail(reason)?.unwrap_or_else(|| REASON_FALLBACK.to_string())
    } else {
        REASON_FALLBACK.to_string()
    };
    // `${controlLabel}` ToString may throw before the template is built.
    let label = template_units(control_label)?;
    // Assemble the message as UTF-16 units so a lone-surrogate label survives.
    let mut units: Vec<u16> = Vec::new();
    units.extend("Model provider \"gemini-web\" could not verify that \"".encode_utf16());
    units.extend(label);
    units.extend("\" is actually active in the Gemini web UI (".encode_utf16());
    units.extend(detail.encode_utf16());
    units.extend(
        "). Rather than silently answering under a model/mode label that may not be accurate, the request was rejected with \"unsupported_control_for_provider\"."
            .encode_utf16(),
    );
    Ok(js_bridge::js::utf16_string(&units))
}
