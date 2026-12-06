//! Port of the private `expandCatalog` in `open-sse/services/copilotModels.js`.
//!
//! `expandCatalog(raw)` filters a Copilot `/models` payload down to
//! chat-capable, policy-enabled, deduplicated `{id, name}` entries. The
//! fetch/cache/refresh orchestration in `resolveCopilotModels` stays JS-side.

use serde_json::{Map, Value, json};

/// UTF-16-unit equality against an ASCII literal.
fn units_is(u: &[u16], s: &str) -> bool {
    u.len() == s.len() && u.iter().copied().eq(s.encode_utf16())
}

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

/// `obj?.key` / boxed `obj.key` read — never throws; primitives and
/// marker stand-ins for non-plain objects miss like JS property reads.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `SameValueZero` for `Set.has`/`Set.add` on wire values.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (js_typeof(a), js_typeof(b)) {
        ("string", "string") => js_bridge::js::string_units(a) == js_bridge::js::string_units(b),
        ("number", "number") => {
            let (x, y) = (
                js_bridge::js::as_number(a).unwrap_or(f64::NAN),
                js_bridge::js::as_number(b).unwrap_or(f64::NAN),
            );
            x == y || (x.is_nan() && y.is_nan())
        }
        ("undefined", "undefined") => true,
        ("boolean", "boolean") => a == b,
        ("bigint", "bigint") => {
            marker(a, "$bigint").and_then(|m| m.as_str())
                == marker(b, "$bigint").and_then(|m| m.as_str())
        }
        ("object", "object") => {
            if a.is_null() || b.is_null() {
                return a.is_null() && b.is_null();
            }
            // Object identities: only the shared Object.prototype singleton
            // ($aliasproto with the same resolved name) compares equal;
            // every other wire object is a distinct identity.
            match (
                marker(a, "$aliasproto").and_then(|m| m.as_str()),
                marker(b, "$aliasproto").and_then(|m| m.as_str()),
            ) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            }
        }
        _ => false,
    }
}

/// `for (const m of raw)` iteration — JS iterable protocol. Strings yield
/// code points (all strings → skipped downstream anyway); Uint8Array/Buffer
/// yield numbers (skipped); Map yields `[k,v]` arrays (skipped by the
/// capabilities check); Set yields its elements; everything else throws
/// `TypeError: raw is not iterable`.
fn iter_items(raw: &Value) -> Result<Vec<Value>, String> {
    const ERR: &str = "TypeError: raw is not iterable";
    match js_typeof(raw) {
        "string" => Ok(Vec::new()), // chars are strings → all skipped
        "object" => {
            if raw.is_null() {
                return Err(ERR.into());
            }
            if let Value::Array(items) = raw {
                return Ok(items.clone());
            }
            if let Some(set) = marker(raw, "$set") {
                return Ok(set.as_array().cloned().unwrap_or_default());
            }
            // $map entries / $bytes numbers / $buffer numbers → all skipped.
            if marker(raw, "$map").is_some()
                || marker(raw, "$bytes").is_some()
                || marker(raw, "$buffer").is_some()
            {
                return Ok(Vec::new());
            }
            Err(ERR.into())
        }
        _ => Err(ERR.into()),
    }
}

/// `expandCatalog(raw)`.
pub fn expand_catalog(raw: Value) -> Result<Value, String> {
    let items = iter_items(&raw)?;
    let mut seen: Vec<Value> = Vec::new();
    let mut models: Vec<Value> = Vec::new();

    for m in &items {
        // `!m || typeof m !== "object"` → continue
        if js_typeof(m) != "object" || m.is_null() {
            continue;
        }
        // `m.capabilities?.type !== "chat"` → continue
        let cap_type = safe_prop(safe_prop(m, "capabilities").unwrap_or(&Value::Null), "type");
        let is_chat = cap_type
            .and_then(js_bridge::js::string_units)
            .is_some_and(|u| units_is(&u, "chat"));
        if !is_chat {
            continue;
        }
        // `m.policy && m.policy.state !== "enabled"` → continue
        if let Some(policy) = safe_prop(m, "policy")
            && js_truthy(policy)
        {
            let enabled = safe_prop(policy, "state")
                .and_then(js_bridge::js::string_units)
                .is_some_and(|u| units_is(&u, "enabled"));
            if !enabled {
                continue;
            }
        }
        // `const id = m.id; if (!id || seen.has(id)) continue;`
        let id = safe_prop(m, "id")
            .cloned()
            .unwrap_or_else(|| json!({"$undefined":true}));
        if !js_truthy(&id) || seen.iter().any(|s| same_value_zero(s, &id)) {
            continue;
        }
        seen.push(id.clone());
        // `{ id, name: m.name || id }`
        let name = match safe_prop(m, "name") {
            Some(n) if js_truthy(n) => n.clone(),
            _ => id.clone(),
        };
        let mut obj = Map::new();
        obj.insert("id".into(), id);
        obj.insert("name".into(), name);
        models.push(Value::Object(obj));
    }

    Ok(Value::Array(models))
}
