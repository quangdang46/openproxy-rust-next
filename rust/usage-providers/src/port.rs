//! Pure core of `src/app/api/usage/providers/route.js`: provider
//! display-name resolution over passed-in data (`route.js:17-31`).
//! `getProviderByAlias`/`AI_PROVIDERS` lookups are static JS
//! constants — the caller passes the resolved config name in
//! (`config_name`); the node-map precedence stays here. DB queries
//! stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// JS truthiness (`if (nodeMap[providerId])`, `if (providerConfig?.name)`).
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Name resolution for one provider (`route.js:23-29`): node name
/// wins when truthy; else the provider-config name when truthy;
/// else the raw provider id.
pub fn resolve_provider_name(
    provider_id: &Value,
    node_name: Option<&Value>,
    config_name: Option<&Value>,
) -> Value {
    if js_truthy(node_name) {
        return node_name.unwrap().clone();
    }
    if js_truthy(config_name) {
        return config_name.unwrap().clone();
    }
    provider_id.clone()
}

/// `{ providers: [...] }` shaping (`route.js:22-33`). `node_map`
/// maps provider id -> node name; `config_names` maps provider id
/// -> `getProviderByAlias(id)?.name ?? AI_PROVIDERS[id]?.name`
/// (resolved JS-side from static constants).
pub fn shape_providers(
    provider_ids: &[Value],
    node_map: &Value,
    config_names: &Value,
) -> Value {
    let providers: Vec<Value> = provider_ids
        .iter()
        .map(|id| {
            let key = match id {
                Value::String(s) => s.as_str(),
                _ => "",
            };
            let node_name = node_map.get(key);
            let config_name = config_names.get(key);
            let name = resolve_provider_name(id, node_name, config_name);
            let mut m = Map::new();
            m.insert("id".into(), id.clone());
            m.insert("name".into(), name);
            Value::Object(m)
        })
        .collect();
    json!({"providers": providers})
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}
