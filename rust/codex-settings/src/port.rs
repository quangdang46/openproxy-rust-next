//! Pure helpers ported from
//! `src/app/api/cli-tools/codex-settings/route.js` (`:18,21,34` and
//! the config-text check); GET/POST/DELETE handlers stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(config)` — TOML text mentions the 9router
/// model provider.
pub fn has_9_router_config(config: &str) -> bool {
    config.contains("model_provider = \"9router\"")
        || config.contains("[model_providers.9router]")
}

/// `parsedToWritable(obj)` — `obj ?? {}`.
pub fn parsed_to_writable(obj: Option<Value>) -> Value {
    match obj {
        None | Some(Value::Null) => Value::Object(Default::default()),
        Some(v) => v,
    }
}

/// `setNestedSection(obj, dottedKey, value)` — creates intermediate
/// objects as needed, then sets the leaf.
pub fn set_nested_section(obj: &mut Value, dotted_key: &str, value: Value) {
    let keys: Vec<&str> = dotted_key.split('.').collect();
    let Some((leaf, parents)) = keys.split_last() else {
        return;
    };
    let mut cur = obj;
    for k in parents {
        let need_new = match cur {
            Value::Object(m) => !m.get(*k).is_some_and(Value::is_object),
            _ => return,
        };
        if need_new {
            if let Value::Object(m) = cur {
                m.insert((*k).to_string(), Value::Object(Default::default()));
            }
        }
        cur = match cur.get_mut(*k) {
            Some(v) => v,
            None => return,
        };
    }
    if let Value::Object(m) = cur {
        m.insert((*leaf).to_string(), value);
    }
}

/// `deleteNestedSection(obj, dottedKey)` — walks the optional chain
/// and deletes the leaf if reached.
pub fn delete_nested_section(obj: &mut Value, dotted_key: &str) {
    let keys: Vec<&str> = dotted_key.split('.').collect();
    let Some((leaf, parents)) = keys.split_last() else {
        return;
    };
    fn walk<'a>(cur: &'a mut Value, parents: &[&str]) -> Option<&'a mut Value> {
        if parents.is_empty() {
            return Some(cur);
        }
        match cur {
            Value::Object(m) => {
                let next = m.get_mut(parents[0])?;
                if next.is_null() {
                    return None;
                }
                walk(next, &parents[1..])
            }
            _ => None,
        }
    }
    if let Some(parent) = walk(obj, parents) {
        if let Value::Object(m) = parent {
            m.shift_remove(*leaf);
        }
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
