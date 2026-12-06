//! The Rust port of `rust/executors-trae-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

use js_bridge::js;
/// `obj[key]` — `null`/`undefined` throw the V8 TypeError, primitives yield
/// `undefined`.
fn prop_or_type_error<'a>(obj: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match obj {
        Value::Object(o) if !js::is_undef(obj) => Ok(o.get(key)),
        Value::Null => Err(format!(
            "Cannot read properties of null (reading '{key}')"
        )),
        v if js::is_undef(v) => Err(format!(
            "Cannot read properties of undefined (reading '{key}')"
        )),
        _ => Ok(None),
    }
}

// ─── flattenQuery ────────────────────────────────────────────────────────────

/// Port of `flattenQuery` (`oracle.mjs`).
pub fn flatten_query(messages: Value) -> Result<Value, String> {
    let items = js::js_iterate(&messages)?;
    let mut parts: Vec<String> = Vec::new();
    for m in &items {
        // `m.content` — evaluated before the role checks.
        let content_prop = prop_or_type_error(m, "content")?;
        let mut content = String::new();
        if let Some(c) = content_prop {
            if js::js_is_string(c) {
                content = js::string_text(c).unwrap_or_default();
            } else if let Value::Array(arr) = c {
                let mut segs: Vec<String> = Vec::new();
                for p in arr {
                    if js::js_is_string(p) {
                        segs.push(js::string_text(p).unwrap_or_default());
                    } else if js::js_truthy(p)
                        && matches!(p, Value::Object(_) | Value::Array(_))
                    {
                        // `String(p.text ?? "")`
                        let t = prop_or_type_error(p, "text")?;
                        let s = match t {
                            Some(x) if !matches!(x, Value::Null) && !js::is_undef(x) => {
                                js::js_to_string(x)
                            }
                            _ => String::new(),
                        };
                        segs.push(s);
                    } else {
                        segs.push(String::new());
                    }
                }
                content = segs.concat();
            }
        }
        let role = prop_or_type_error(m, "role")?;
        if js::strict_eq_str(role, "system") {
            parts.push(format!("[System]\n{content}"));
        } else if js::strict_eq_str(role, "assistant") {
            parts.push(format!("[Assistant]\n{content}"));
        } else {
            parts.push(content);
        }
    }
    // `JSON.stringify([{ type: "text", data: { content: parts.join("\n\n") } }])`
    let joined = parts.join("\n\n");
    let mut data = Map::new();
    data.insert("content".to_string(), json!(joined));
    let mut block = Map::new();
    block.insert("type".to_string(), json!("text"));
    block.insert("data".to_string(), Value::Object(data));
    let text = js::js_stringify(&Value::Array(vec![Value::Object(block)]))?
        .unwrap_or_else(|| "null".to_string());
    Ok(Value::String(text))
}
