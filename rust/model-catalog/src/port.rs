//! The Rust port of `src/lib/modelCatalog/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use std::collections::HashMap;

const LIMIT_TOLERANCE: f64 = 0.1;

const MODALITY_BY_INPUT: &[(&str, &str)] = &[
    ("image", "vision"),
    ("pdf", "pdf"),
    ("audio", "audioInput"),
    ("video", "videoInput"),
];

fn provider_alias(provider: &str) -> Option<&'static str> {
    Some(match provider {
        "github" => "github-copilot",
        "glm" => "zai",
        "glm-cn" => "zhipuai",
        "claude" => "anthropic",
        "gemini" => "google",
        "kimi" => "moonshotai",
        "kimi-cn" => "moonshotai-cn",
        "qwen" => "alibaba",
        "qwen-cn" => "alibaba-cn",
        "zhipu" => "zhipuai",
        "hunyuan" => "tencent",
        "doubao" => "volcengine",
        "cloudflare-ai" => "cloudflare-workers-ai",
        _ => return None,
    })
}

/// "zai-org/GLM-4.6V:free" -> "glm-4.6v"
fn base_id(model_id: &str) -> String {
    let without_vendor = model_id.rsplit('/').next().unwrap_or(model_id);
    without_vendor
        .to_lowercase()
        .split(':')
        .next()
        .unwrap_or("")
        .to_string()
}

/// The wire marker the JS adapter emits for `undefined`.
fn is_undefined(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Object(m)) => m.len() == 1 && m.contains_key("$undefined"),
        _ => false,
    }
}

/// Property-key coercion (`obj[key]`, template literals): strings stay,
/// numbers/bools stringify, null -> "null", undefined/missing -> "undefined".
fn prop_key(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(_)) => "[object Object]".to_string(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::Null => "".to_string(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => n.to_string(),
                Value::String(s) => s.clone(),
                _ => "".to_string(),
            })
            .collect::<Vec<_>>()
            .join(","),
    }
}

fn field<'a>(entry: &'a Value, key: &str) -> Option<&'a Value> {
    if is_undefined(Some(entry)) {
        return None;
    }
    entry.get(key).filter(|v| !is_undefined(Some(v)))
}

/// `Object.entries(v)`: objects and arrays by index, strings by code unit,
/// other primitives yield nothing; null/undefined throw.
fn object_entries(v: &Value) -> Result<Vec<(String, Value)>, String> {
    match v {
        Value::Object(m) => {
            // JS orders canonical integer keys numerically first.
            let mut int_keys: Vec<(u64, &String)> = Vec::new();
            let mut rest: Vec<&String> = Vec::new();
            for k in m.keys() {
                match canonical_index(k) {
                    Some(i) => int_keys.push((i, k)),
                    None => rest.push(k),
                }
            }
            int_keys.sort_by_key(|(i, _)| *i);
            Ok(int_keys
                .into_iter()
                .map(|(_, k)| (k.clone(), m[k].clone()))
                .chain(rest.into_iter().map(|k| (k.clone(), m[k].clone())))
                .collect())
        }
        Value::Array(a) => Ok(a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect()),
        Value::String(s) => Ok(s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect()),
        Value::Null => Err("Cannot convert undefined or null to object".into()),
        _ => Ok(Vec::new()),
    }
}

fn canonical_index(key: &str) -> Option<u64> {
    if key.is_empty() || key.starts_with('0') && key.len() > 1 {
        return None;
    }
    if !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    (n < u32::MAX as u64).then_some(n)
}

/// `for (const x of v)`: arrays and strings iterate; anything else throws.
fn js_iterate(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(a) => Ok(a.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err("value is not iterable".into()),
    }
}

/// `model?.modalities?.input || []` iterated with `for...of`.
fn iter_inputs(v: Option<&Value>) -> Result<Vec<String>, String> {
    match v {
        None => Ok(Vec::new()),
        Some(other) if js_falsy(Some(other)) => Ok(Vec::new()),
        Some(other) => js_iterate(other).map(|items| {
            items
                .iter()
                .map(|i| match i {
                    Value::String(s) => s.clone(),
                    Value::Null => String::new(),
                    Value::Bool(b) => b.to_string(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                })
                .collect()
        }),
    }
}

/// JS truthiness.
fn js_falsy(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Null) => true,
        Some(Value::Bool(b)) => !*b,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(s)) => s.is_empty(),
        _ => false,
    }
}

/// JS ToNumber for the numeric fields we read.
fn js_to_f64(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                Some(0.0)
            } else {
                t.parse::<f64>().ok()
            }
        }
        Some(Value::Bool(b)) => Some(if *b { 1.0 } else { 0.0 }),
        Some(Value::Null) | None => Some(0.0),
        _ => None,
    }
}

fn js_gt_zero(v: Option<&Value>) -> bool {
    js_to_f64(v).map(|n| n > 0.0).unwrap_or(false)
}

/// `Math.abs(a - b) / b > LIMIT_TOLERANCE`, NaN-safe like JS.
fn exceeds_tolerance(delta_value: Option<&Value>, current: Option<&Value>) -> bool {
    let (Some(a), Some(b)) = (js_to_f64(delta_value), js_to_f64(current)) else {
        return false;
    };
    (a - b).abs() / b > LIMIT_TOLERANCE
}

/// Port of `build` (`src/lib/modelCatalog/sync.js:80`).
pub fn build(catalog: Value, entries: Value) -> Result<Value, String> {
    let entries_items = js_iterate(&entries)?;

    // upstream provider key -> local provider keys that resolve to it
    let mut local_ids: HashMap<String, Vec<String>> = HashMap::new();
    for entry in &entries_items {
        // `const { provider } = entry`: null/undefined entries throw.
        if matches!(entry, Value::Null) || is_undefined(Some(entry)) {
            return Err("Cannot destructure property of null or undefined".into());
        }
        let provider = field(entry, "provider");
        let provider_key = prop_key(provider);
        let upstream_key = match provider.and_then(Value::as_str) {
            Some(p) => provider_alias(p).unwrap_or(p).to_string(),
            None => provider_key.clone(),
        };
        let locals = local_ids.entry(upstream_key).or_default();
        if !locals.contains(&provider_key) {
            locals.push(provider_key);
        }
    }

    let catalog_entries = object_entries(&catalog)?;

    let mut models = Map::new();
    let mut by_provider: HashMap<String, Map<String, Value>> = HashMap::new();

    for (provider_id, provider) in &catalog_entries {
        let locals: Vec<String> = match local_ids.get(provider_id) {
            Some(l) => l.clone(),
            None => vec![provider_id.clone()],
        };

        let mut models_by_id: Map<String, Value> = Map::new();
        // `Object.entries(provider?.models || {})`
        let provider_models = match field(provider, "models") {
            Some(m) if !js_falsy(Some(m)) => object_entries(m)?,
            _ => Vec::new(),
        };

        let mut seen: Vec<String> = Vec::new();
        for (model_id, model) in &provider_models {
            let id = base_id(model_id);
            models_by_id.insert(id.clone(), model.clone());
            if seen.contains(&id) {
                continue;
            }
            seen.push(id.clone());

            let mut declared = Map::new();
            let inputs = iter_inputs(field(model, "modalities").and_then(|m| field(m, "input")))?;
            for input in inputs {
                if let Some((_, key)) = MODALITY_BY_INPUT.iter().find(|(k, _)| *k == input) {
                    declared.insert(key.to_string(), Value::Bool(true));
                }
            }
            if !declared.is_empty() {
                for local in &locals {
                    models.insert(format!("{local}:{id}"), Value::Object(declared.clone()));
                }
                if !locals.contains(provider_id) {
                    models.insert(
                        format!("{provider_id}:{id}"),
                        Value::Object(declared.clone()),
                    );
                }
            }
        }
        by_provider.insert(provider_id.clone(), models_by_id);
    }

    let mut providers = Map::new();
    for entry in &entries_items {
        if matches!(entry, Value::Null) || is_undefined(Some(entry)) {
            return Err("Cannot destructure property of null or undefined".into());
        }
        let provider = prop_key(field(entry, "provider"));
        let model_raw = field(entry, "model");
        let context_length = field(entry, "contextLength");

        let catalog_has_provider = catalog_entries.iter().any(|(k, _)| *k == provider);
        let upstream = if catalog_has_provider {
            Some(provider.clone())
        } else {
            provider_alias(&provider)
                .filter(|a| catalog_entries.iter().any(|(k, _)| k == a))
                .map(str::to_string)
        };
        let Some(upstream) = upstream else { continue };
        let Some(models_by_id) = by_provider.get(&upstream) else {
            continue;
        };
        // `byProvider[upstream]?.[baseId(model)]`: baseId runs once the
        // provider bucket exists; a non-string model throws inside it.
        let Some(model_str) = model_raw.and_then(Value::as_str) else {
            return Err("modelId.includes is not a function".into());
        };
        let Some(model_entry) = models_by_id.get(&base_id(model_str)) else {
            continue;
        };

        let limit = field(model_entry, "limit").cloned().unwrap_or(Value::Null);
        let context = field(&limit, "context");
        let output = field(&limit, "output");
        let current = field(entry, "current");

        // `current.contextWindow` / `current.maxOutput` throw a TypeError
        // when `current` is null or undefined — but only on the code path
        // that actually reads them.
        let current_field = |key: &str| -> Result<Option<&Value>, String> {
            match current {
                None => Err("Cannot read properties of undefined".into()),
                Some(Value::Null) => Err("Cannot read properties of null".into()),
                Some(c) => Ok(field(c, key)),
            }
        };

        let mut delta = Map::new();
        if js_gt_zero(context)
            && js_falsy(context_length)
            && exceeds_tolerance(context, current_field("contextWindow")?)
        {
            delta.insert(
                "contextWindow".to_string(),
                context.cloned().unwrap_or(Value::Null),
            );
        }
        if js_gt_zero(output) && exceeds_tolerance(output, current_field("maxOutput")?) {
            delta.insert(
                "maxOutput".to_string(),
                output.cloned().unwrap_or(Value::Null),
            );
        }
        if !delta.is_empty() {
            // `(providers[provider] ||= {})[model] = delta` — assignment,
            // not merge.
            if !providers.contains_key(&provider) {
                providers.insert(provider.clone(), Value::Object(Map::new()));
            }
            if let Some(Value::Object(o)) = providers.get_mut(&provider) {
                o.insert(model_str.to_string(), Value::Object(delta));
            }
        }
    }

    let mut out = Map::new();
    out.insert("models".to_string(), Value::Object(models));
    out.insert("providers".to_string(), Value::Object(providers));
    Ok(Value::Object(out))
}
