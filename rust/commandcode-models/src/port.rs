//! Port of `parseCommandCodeModels` from `open-sse/services/commandcodeModels.js`.
//!
//! `resolveCommandCodeModels` (fetch + static fallback decision) stays
//! JS-side; `COMMANDCODE_MODELS_URL` is a const export kept JS-side.

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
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

/// JS truthiness for wire values (marker-aware).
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
            .is_some_and(|s| s.parse::<i128>().map(|n| n != 0).unwrap_or(true)),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// JS `null`/`undefined` — the `??` skip condition.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `obj.key` / `obj?.key` — never throws on the shapes reaching it;
/// primitives and marker stand-ins miss like JS boxed reads.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// UTF-16-unit equality against an ASCII literal.
fn units_is(u: &[u16], s: &str) -> bool {
    u.len() == s.len() && u.iter().copied().eq(s.encode_utf16())
}

/// `model.display?.X` — two-level optional read.
fn display_prop<'a>(model: &'a Value, key: &str) -> Option<&'a Value> {
    safe_prop(safe_prop(model, "display").unwrap_or(&Value::Null), key)
}

/// `parseCommandCodeModels(data)`.
pub fn parse_command_code_models(data: Value) -> Result<Value, String> {
    // `Array.isArray(data?.data) ? data.data : []`
    let items: &[Value] = match safe_prop(&data, "data") {
        Some(Value::Array(a)) => a,
        _ => &[],
    };

    let mut out: Vec<Value> = Vec::new();
    for model in items {
        // `.filter((model) => model?.id && !model.hidden)`
        let id = safe_prop(model, "id");
        if !id.is_some_and(js_truthy) {
            continue;
        }
        if safe_prop(model, "hidden").is_some_and(js_truthy) {
            continue;
        }

        let modalities: &[Value] = match safe_prop(model, "inputModalities") {
            Some(Value::Array(a)) => a,
            _ => &[],
        };
        let efforts: &[Value] = match safe_prop(model, "reasoningEfforts") {
            Some(Value::Array(a)) => a,
            _ => &[],
        };

        // `model.display?.label || model.name || model.id`
        let name = [display_prop(model, "label"), safe_prop(model, "name"), id]
            .into_iter()
            .flatten()
            .find(|v| js_truthy(v))
            .cloned()
            .expect("id is truthy — chain always terminates");

        // `model.display?.description || null`
        let description = display_prop(model, "description")
            .filter(|v| js_truthy(v))
            .cloned()
            .unwrap_or(Value::Null);

        // `model.maxOutputTokens ?? undefined`
        let max_output = match safe_prop(model, "maxOutputTokens") {
            Some(v) if !is_nullish(v) => v.clone(),
            _ => js_bridge::js::undefined(),
        };

        // `modalities.includes("image")` — SameValueZero; only JS strings
        // equal "image" (UTF-16 units compare).
        let is_vl = modalities
            .iter()
            .any(|m| js_bridge::js::string_units(m).is_some_and(|u| units_is(&u, "image")));

        let mut obj = Map::new();
        obj.insert("id".into(), id.unwrap().clone());
        obj.insert("name".into(), name);
        obj.insert("description".into(), description);
        // `contextLength: model.context_length` — own-prop even when undefined.
        obj.insert(
            "contextLength".into(),
            safe_prop(model, "context_length")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
        );
        obj.insert("maxOutputTokens".into(), max_output);
        obj.insert("isVL".into(), Value::Bool(is_vl));
        obj.insert("isReasoning".into(), Value::Bool(!efforts.is_empty()));
        out.push(Value::Object(obj));
    }

    Ok(Value::Array(out))
}
