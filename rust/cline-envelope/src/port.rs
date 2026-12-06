//! Port of `open-sse/shared/clineEnvelope.js` — `unwrapClineEnvelope`.
//!
//! The provider opt-in set (`PROVIDERS[id].quirks.clineEnvelope`) is a
//! registry snapshot in `quirks-data.json`, generated from
//! `open-sse/providers/index.js` at port time (only `cline` and
//! `clinepass` opt in). Registry drift after the snapshot is a documented
//! limitation, same convention as `provider.js`'s `providers.json`.

use serde_json::Value;

// ---- shared JS-semantics helpers (same conventions as sibling crates) ---------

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
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// `obj.key` read that never throws: nullish/primitive → miss.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `PROVIDERS[provider]?.quirks?.clineEnvelope` against the snapshot.
fn cline_envelope_opt_in(provider: &str) -> bool {
    use std::sync::OnceLock;
    static MAP: OnceLock<Value> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        serde_json::from_str(include_str!("../quirks-data.json")).unwrap_or(Value::Null)
    });
    map.get(provider).is_some_and(js_truthy)
}

/// JS `ToPropertyKey` for the `PROVIDERS[provider]` lookup: primitives
/// stringify, arrays comma-join, other objects become `"[object X]"`.
fn js_prop_key(v: &Value) -> String {
    match js_typeof(v) {
        "string" => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        "number" => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        "boolean" => match v {
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        },
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string(),
        "object" => {
            if v.is_null() {
                "null".into()
            } else if let Value::Array(a) = v {
                a.iter().map(js_prop_key).collect::<Vec<_>>().join(",")
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else if marker(v, "$bytes").is_some() {
                // Uint8Array `toString()` comma-joins byte values.
                marker(v, "$bytes")
                    .and_then(|b| b.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_u64())
                            .map(|n| n.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .unwrap_or_default()
            } else if marker(v, "$buffer").is_some() {
                // Buffer#toString() is UTF-8 decode (U+FFFD on invalid
                // sequences) — Buffer.from('cline') keys as "cline".
                let bytes = marker(v, "$buffer")
                    .and_then(|b| b.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|b| {
                                js_bridge::js::as_number(b)
                                    .map(|n| {
                                        if !n.is_finite() {
                                            0u8
                                        } else {
                                            n.trunc().rem_euclid(256.0) as u8
                                        }
                                    })
                                    .unwrap_or(0)
                            })
                            .collect::<Vec<u8>>()
                    })
                    .unwrap_or_default();
                String::from_utf8_lossy(&bytes).into_owned()
            } else if marker(v, "$date").is_some() {
                // Date#toString is locale/TZ-bound — cannot match the wire.
                "Invalid Date".into()
            } else {
                "[object Object]".into()
            }
        }
        _ => "undefined".into(),
    }
}

/// Port of `unwrapClineEnvelope` (`open-sse/shared/clineEnvelope.js:14`).
pub fn unwrap_cline_envelope(body: Value, provider: Value) -> Result<Value, String> {
    // `if (!provider || !PROVIDERS[provider]?.quirks?.clineEnvelope) return body;`
    if !js_truthy(&provider) || !cline_envelope_opt_in(&js_prop_key(&provider)) {
        return Ok(body);
    }
    // `const { success, data } = body || {};` — falsy body destructures `{}`.
    let (success, data) = if js_truthy(&body) {
        (safe_prop(&body, "success"), safe_prop(&body, "data"))
    } else {
        (None, None)
    };
    // `if (success !== true || !data || typeof data !== "object" ||
    //     Array.isArray(data)) return body;`
    let data = match data {
        Some(d)
            if matches!(success, Some(Value::Bool(true)))
                && js_truthy(d)
                && js_typeof(d) == "object"
                && !d.is_array() =>
        {
            d.clone()
        }
        _ => return Ok(body),
    };
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unwraps_only_for_opted_in_providers() {
        let inner = json!({"choices": []});
        let body = json!({"success": true, "data": inner});
        assert_eq!(
            unwrap_cline_envelope(body.clone(), "cline".into()).unwrap(),
            inner
        );
        assert_eq!(
            unwrap_cline_envelope(body.clone(), "clinepass".into()).unwrap(),
            inner
        );
        // alias and unknown providers pass through
        for p in ["cl", "deepseek", "__proto__", "constructor", ""] {
            assert_eq!(unwrap_cline_envelope(body.clone(), p.into()).unwrap(), body);
        }
    }

    #[test]
    fn envelope_guards() {
        for b in [
            json!({"success": false, "data": {"usage": {}}}),
            json!({"success": "true", "data": {"usage": {}}}),
            json!({"success": 1, "data": {"usage": {}}}),
            json!({"success": true}),
            json!({"success": true, "data": null}),
            json!({"success": true, "data": []}),
            json!({"success": true, "data": "x"}),
            json!({"success": true, "data": 0}),
            json!({}),
            json!(null),
            json!(0),
            json!(""),
            json!([1, 2]),
        ] {
            assert_eq!(
                unwrap_cline_envelope(b.clone(), "cline".into()).unwrap(),
                b,
                "{b}"
            );
        }
        // data may itself be an empty object
        assert_eq!(
            unwrap_cline_envelope(json!({"success": true, "data": {}}), "cline".into()).unwrap(),
            json!({})
        );
    }
}
