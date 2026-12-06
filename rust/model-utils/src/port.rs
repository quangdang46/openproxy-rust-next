//! Port of `open-sse/services/model.js` (sync exports).
//!
//! `ALIAS_TO_PROVIDER_ID` is embedded as `alias-map.json` — a snapshot of the
//! map built from `open-sse/providers/registry/index.js` + MEDIA_ONLY_ALIASES
//! at port time (regenerate with `gen-alias-map.mjs` when the registry
//! changes). `getModelInfoCore` stays JS-side (async aliases getter); the
//! adapter calls these ported primitives.

use serde_json::{Map, Value, json};
use std::sync::LazyLock;

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            !is_undef(v)
        }
    }
}

fn js_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
    }
}

/// JS `String(v)` / object-key coercion.
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() || is_undef(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(x) = js_bridge::js::as_number(v) {
                    return js_bridge::js::number_to_string(x);
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".to_string()
        }
    }
}

fn strict_eq_val(a: &Value, b: &Value) -> bool {
    if is_undef(a) || is_undef(b) {
        return is_undef(a) && is_undef(b);
    }
    match (js_bridge::js::as_number(a), js_bridge::js::as_number(b)) {
        (Some(x), Some(y)) => return x == y,
        (Some(_), None) | (None, Some(_)) => return false,
        (None, None) => {}
    }
    match (js_str(a), js_str(b)) {
        (Some(x), Some(y)) => return x == y,
        (Some(_), None) | (None, Some(_)) => return false,
        (None, None) => {}
    }
    a == b
}

// ---- embedded alias map -------------------------------------------------------

static ALIAS_MAP: LazyLock<Value> = LazyLock::new(|| {
    js_bridge::js::from_json(include_str!("../alias-map.json")).expect("alias-map.json")
});

/// `Object.prototype` own member names. `ALIAS_TO_PROVIDER_ID[k]` for these
/// returns the inherited member (function, or `Object.prototype` itself for
/// `"__proto__"`) — serialized as `{"$aliasproto": name}` and revived to the
/// real value by index.cjs.
const OBJ_PROTO_MEMBERS: &[&str] = &[
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__proto__",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

fn alias_lookup(key: &str) -> Option<Value> {
    if let Some(v) = ALIAS_MAP.get(key) {
        // Map values are non-empty provider-id strings → always truthy.
        return js_truthy(v).then(|| v.clone());
    }
    OBJ_PROTO_MEMBERS
        .contains(&key)
        .then(|| json!({ "$aliasproto": key }))
}

// ---- helpers -----------------------------------------------------------------

fn type_error_not_fn(name: &str) -> String {
    format!("TypeError: {name} is not a function")
}

/// `v.includes("/")` + `v.indexOf("/")` + slices, for strings (UTF-16 units)
/// and arrays (element `=== "/"`). `recv` names the receiver for the
/// `X.includes is not a function` TypeError. Returns (providerOrAlias, model).
fn split_first_slash(v: &Value, recv: &str) -> Result<Option<(Value, Value)>, String> {
    if let Some(u) = js_bridge::js::string_units(v) {
        let needle = js_bridge::utf16::units("/");
        return Ok(js_bridge::utf16::index_of(&u, &needle, 0).map(|i| {
            (
                js_bridge::js::utf16_string(&u[..i]),
                js_bridge::js::utf16_string(&u[i + 1..]),
            )
        }));
    }
    if let Value::Array(a) = v {
        let slash = json!("/");
        let pos = a.iter().position(|x| strict_eq_val(x, &slash));
        return Ok(pos.map(|i| {
            (
                Value::Array(a[..i].to_vec()),
                Value::Array(a[i + 1..].to_vec()),
            )
        }));
    }
    Err(type_error_not_fn(&format!("{recv}.includes")))
}

/// `x.includes("/")` truthiness without slicing.
fn includes_slash(v: &Value, recv: &str) -> Result<bool, String> {
    if let Some(u) = js_bridge::js::string_units(v) {
        let needle = js_bridge::utf16::units("/");
        return Ok(js_bridge::utf16::index_of(&u, &needle, 0).is_some());
    }
    if let Value::Array(a) = v {
        let slash = json!("/");
        return Ok(a.iter().any(|x| strict_eq_val(x, &slash)));
    }
    Err(type_error_not_fn(&format!("{recv}.includes")))
}

// ---- exports ------------------------------------------------------------------

/// `resolveProviderAlias(aliasOrId)` → `ALIAS_TO_PROVIDER_ID[k] || aliasOrId`.
/// Keys colliding with `Object.prototype` members return the inherited member
/// (a `{"$aliasproto": name}` sentinel revived by index.cjs).
pub fn resolve_provider_alias(alias_or_id: Value) -> Result<Value, String> {
    let key = js_to_string(&alias_or_id);
    if let Some(v) = alias_lookup(&key) {
        return Ok(v);
    }
    Ok(alias_or_id)
}

/// `parseModel(modelStr)`.
pub fn parse_model(model_str: Value) -> Result<Value, String> {
    if !js_truthy(&model_str) {
        return Ok(json!({
            "provider": null, "model": null, "isAlias": false, "providerAlias": null
        }));
    }
    match split_first_slash(&model_str, "modelStr")? {
        Some((provider_or_alias, model)) => {
            let provider = resolve_provider_alias(provider_or_alias.clone())?;
            Ok(json!({
                "provider": provider,
                "model": model,
                "isAlias": false,
                "providerAlias": provider_or_alias,
            }))
        }
        None => Ok(json!({
            "provider": null, "model": model_str, "isAlias": true, "providerAlias": null
        })),
    }
}

/// `resolveModelAliasFromMap(alias, aliases)`.
pub fn resolve_model_alias_from_map(alias: Value, aliases: Value) -> Result<Value, String> {
    if !js_truthy(&aliases) {
        return Ok(Value::Null);
    }
    let resolved = member_get(&aliases, &alias);
    let Some(resolved) = resolved else {
        return Ok(Value::Null);
    };
    if !js_truthy(&resolved) {
        return Ok(Value::Null);
    }
    // `typeof resolved === "string" && resolved.includes("/")`
    if js_bridge::js::string_units(&resolved).is_some() {
        if includes_slash(&resolved, "resolved")?
            && let Some((poa, model)) = split_first_slash(&resolved, "resolved")?
        {
            let provider = resolve_provider_alias(poa)?;
            let mut m = Map::new();
            m.insert("provider".into(), provider);
            m.insert("model".into(), model);
            return Ok(Value::Object(m));
        }
        return Ok(Value::Null);
    }
    // `typeof resolved === "object" && resolved.provider && resolved.model`
    // (arrays are objects too; null was filtered by !resolved).
    if matches!(resolved, Value::Object(_) | Value::Array(_)) {
        let p = member_get(&resolved, &json!("provider"));
        let mm = member_get(&resolved, &json!("model"));
        if let (Some(p), Some(mm)) = (p, mm)
            && js_truthy(&p)
            && js_truthy(&mm)
        {
            let provider = resolve_provider_alias(p)?;
            let mut m = Map::new();
            m.insert("provider".into(), provider);
            m.insert("model".into(), mm);
            return Ok(Value::Object(m));
        }
    }
    Ok(Value::Null)
}

/// `aliases[key]` — objects by coerced key, strings/arrays by index/length,
/// Map/Set markers and primitives → undefined. `$utf16` markers are strings.
fn member_get(v: &Value, key: &Value) -> Option<Value> {
    let k = js_to_string(key);
    // String semantics cover plain strings and $utf16 markers.
    if js_bridge::js::string_units(v).is_some() || matches!(v, Value::String(_)) {
        return member_get_indexed(v, &k);
    }
    match v {
        Value::Object(m) => {
            // $map/$set markers are Map/Set in JS — property reads → undefined.
            if m.len() == 1 && (m.contains_key("$map") || m.contains_key("$set")) {
                return None;
            }
            m.get(&k).filter(|x| !is_undef(x)).cloned()
        }
        Value::Array(_) => member_get_indexed(v, &k),
        _ => None,
    }
}

fn member_get_indexed(v: &Value, k: &str) -> Option<Value> {
    if k == "length" {
        return Some(match v {
            Value::String(_) => {
                json!(js_bridge::js::string_units(v).map(|u| u.len()).unwrap_or(0))
            }
            Value::Array(a) => json!(a.len()),
            // $utf16 marker object
            _ => json!(js_bridge::js::string_units(v).map(|u| u.len()).unwrap_or(0)),
        });
    }
    // Canonical array index only: "0"/"42" yes; "01", "1.5", "-1",
    // " 1", "" → undefined (JS named-property lookup misses).
    let idx = canonical_index(k)?;
    if js_bridge::js::string_units(v).is_some() {
        let u = js_bridge::js::string_units(v)?;
        return u.get(idx).map(|c| js_bridge::js::utf16_string(&[*c]));
    }
    if let Value::Array(a) = v {
        return a.get(idx).cloned().filter(|x| !is_undef(x));
    }
    None
}

/// JS canonical numeric index: all digits, no leading zeros (except "0"),
/// value < 2^53 (beyond that `arr[n]` is still a named prop — absent →
/// undefined either way, so the bound only needs to avoid overflow).
fn canonical_index(k: &str) -> Option<usize> {
    if k.is_empty() || !k.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if k.len() > 1 && k.starts_with('0') {
        return None;
    }
    k.parse::<usize>().ok()
}

/// `inferProviderFromModelName(modelName)` — private in JS; the adapter's
/// `getModelInfoCore` uses it. `MODEL_PREFIX_PROVIDERS` is `^`-anchored only.
pub fn infer_provider_from_model_name(model_name: Value) -> Result<Value, String> {
    if !js_truthy(&model_name) {
        return Ok(json!("openai"));
    }
    let Some(u) = js_bridge::js::string_units(&model_name) else {
        return Err(type_error_not_fn("modelName.toLowerCase"));
    };
    // JS `toLowerCase` — Unicode default; operate on the lossy-decoded string.
    // (Lone surrogates can't produce ASCII prefix chars either way.)
    let m = String::from_utf16_lossy(&u).to_lowercase();
    Ok(json!(infer_provider(&m)))
}

fn infer_provider(m: &str) -> &'static str {
    let b = m.as_bytes();
    let starts = |p: &str| m.starts_with(p);
    if m == "codex-auto-review" {
        return "codex";
    }
    if starts("gpt-") {
        let rest = &b[4..];
        if (rest.first() == Some(&b'5') || rest.first() == Some(&b'6'))
            && rest.get(1) == Some(&b'.')
        {
            return "codex"; // ^gpt-[56]\.
        }
        if starts("gpt-6-") {
            return "codex";
        }
        if starts("gpt-daybreak-") {
            return "codex";
        }
        if starts("gpt-reserve") {
            return "codex";
        }
    }
    if starts("claude-") {
        return "anthropic";
    }
    // ^(us|eu|ap|global)\.(anthropic|meta|amazon|mistral|xai)\.
    for region in ["us.", "eu.", "ap.", "global."] {
        if let Some(rest) = m.strip_prefix(region) {
            for svc in ["anthropic.", "meta.", "amazon.", "mistral.", "xai."] {
                if rest.starts_with(svc) {
                    return "bedrock";
                }
            }
        }
    }
    if starts("gemini-") {
        return "gemini";
    }
    if starts("gpt-") {
        return "openai";
    }
    // ^o[134]
    if b.len() >= 2 && b[0] == b'o' && matches!(b[1], b'1' | b'3' | b'4') {
        return "openai";
    }
    if starts("deepseek-") {
        return "openrouter";
    }
    "openai"
}
