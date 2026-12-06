//! Pure helper ported from `src/app/api/models/route.js` (the custom
//! models filter + fullModel/routedModel shaping); the DB reads
//! (`getModelAliases`/`getCustomModels`/`getDisabledModels`), the
//! capability table lookup and the NextResponse handlers stay JS —
//! `provider_alias`/`alias_to_id` are passed in as data.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `fullModel = ${provider}/${model}` for built-in rows (`route.js:21`).
pub fn full_model(provider: &str, model: &str) -> String {
    format!("{provider}/{model}")
}

/// `routedModel = ${providerAlias}/${model}` (`route.js:23`), where
/// `providerAlias = getProviderAlias(provider) || provider`
/// (`route.js:22`).
pub fn routed_model(provider_alias: &str, model: &str) -> String {
    format!("{provider_alias}/{model}")
}

/// The custom-models filter (`route.js:51-55`): keeps a row only when
/// it has a truthy `id`, its kind — `(m.kind || m.type || "llm")` —
/// is `"llm"`, and `` `${providerAlias}/${id}` `` is shadowed by
/// neither `seenRouted` nor `seenFull`.
fn truthy_str<'a>(v: Option<&'a Value>) -> Option<&'a str> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub fn filter_custom(custom: &[Value], seen_full: &[String], seen_routed: &[String]) -> Vec<Value> {
    custom
        .iter()
        .filter(|m| {
            let id = truthy_str(m.get("id"));
            let id = match id {
                Some(id) => id,
                None => return false,
            };
            let kind = truthy_str(m.get("kind")).or_else(|| truthy_str(m.get("type"))).unwrap_or("llm");
            if kind != "llm" {
                return false;
            }
            let key = format!("{}/{}", m.get("providerAlias").and_then(Value::as_str).unwrap_or_default(), id);
            if seen_routed.iter().any(|s| s == &key) {
                return false;
            }
            !seen_full.iter().any(|s| s == &key)
        })
        .cloned()
        .collect()
}

/// Shapes one surviving custom row (`route.js:56-76`) minus the
/// capability lookup: `providerId = ALIAS_TO_ID[providerAlias] ||
/// providerAlias` (`route.js:58`) resolves the id used for that
/// lookup; `caps` starts from the lookup result passed in and is
/// overridden by the stored `m.caps` (`route.js:67-74`). `name` falls
/// back to the id (`route.js:63`); `alias` (from `modelAliases`,
/// `route.js:66`) resolves through the `aliases` map param.
pub fn shape_custom(m: &Value, alias_to_id: &Map<String, Value>, caps: &Value, aliases: &Map<String, Value>) -> (String, Value) {
    let pa = m.get("providerAlias").and_then(Value::as_str).unwrap_or_default();
    let id = m.get("id").and_then(Value::as_str).unwrap_or_default();
    let full = format!("{pa}/{id}");
    let provider_id = alias_to_id
        .get(pa)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(pa)
        .to_string();
    let name = m
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(id);
    let alias = aliases
        .get(&full)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(id)
        .to_string();
    let mut merged: Map<String, Value> = caps.as_object().cloned().unwrap_or_default();
    if let Some(stored) = m.get("caps").and_then(Value::as_object) {
        for (k, v) in stored {
            merged.insert(k.clone(), v.clone());
        }
    }
    let shaped = json!({
        "provider": pa,
        "model": id,
        "name": name,
        "fullModel": full,
        "routedModel": full,
        "alias": alias,
        "caps": merged,
    });
    (provider_id, shaped)
}

/// `seenFull`/`seenRouted` builders (`route.js:49-50`).
pub fn seen_sets(models: &[Value]) -> (Vec<String>, Vec<String>) {
    let full: Vec<String> = models
        .iter()
        .filter_map(|m| m.get("fullModel").and_then(Value::as_str).map(str::to_string))
        .collect();
    let routed: Vec<String> = models
        .iter()
        .filter_map(|m| m.get("routedModel").and_then(Value::as_str).map(str::to_string))
        .collect();
    (full, routed)
}

/// PUT body validation core (`route.js:91-93`): both `model` and
/// `alias` must be truthy. Returns `Some(body)` for the 400 response
/// `{ error: "Model and alias required" }`, else `None`.
pub fn put_validation_error(body: &Value) -> Option<Value> {
    let truthy = |k: &str| match body.get(k) {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    };
    if !truthy("model") || !truthy("alias") {
        Some(json!({ "error": "Model and alias required" }))
    } else {
        None
    }
}

/// PUT duplicate-alias check (`route.js:98-104`): returns `Some(true)`
/// for the 400 `{ error: "Alias already in use" }` when another key
/// already maps to `alias`.
pub fn alias_conflict(model_aliases: &Map<String, Value>, model: &str, alias: &str) -> bool {
    model_aliases
        .iter()
        .any(|(key, val)| val.as_str() == Some(alias) && key != model)
}

/// GET handler — stays JS (DB reads + capability lookup + NextResponse).
pub async fn get(stdout: &mut String) -> Result<Value, String> {
    let _ = stdout;
    Err("js_only: GET route handler stays JS".to_string())
}

/// PUT handler — stays JS (DB write + NextResponse).
pub async fn put(request: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, stdout);
    Err("js_only: PUT route handler stays JS".to_string())
}
