//! The Rust port of `open-sse/utils/sse.js`.
//!
//! `sseChunk` / `chatChunkSse` — SSE frame builders around `JSON.stringify`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn as_bytes(v: &Value) -> Option<Vec<u8>> {
    marker(v, "$bytes")?.as_array().map(|a| {
        a.iter()
            .filter_map(|x| x.as_u64().map(|n| n as u8))
            .collect()
    })
}

/// JS `JSON.stringify` for a wire value. `undefined` inside objects is
/// omitted; inside arrays it becomes `null`. BigInt throws.
fn write_json(v: &Value, out: &mut String) -> Result<(), String> {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() {
                out.push_str(&js_bridge::js::number_to_string(f));
            } else {
                out.push_str("null");
            }
        }
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if is_undef(item) {
                    out.push_str("null");
                } else {
                    write_json(item, out)?;
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            if let Some(b) = as_bytes(v) {
                out.push('{');
                for (i, byte) in b.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&format!("\"{i}\":{byte}"));
                }
                out.push('}');
                return Ok(());
            }
            if o.len() == 1 {
                if marker(v, "$bigint").is_some() {
                    return Err("TypeError: Do not know how to serialize a BigInt".into());
                }
                // Revived non-JSON types stringify as: Date → ISO (toJSON) or
                // null when invalid; Map/Set → "{}"; Buffer → {"type":"Buffer",...}.
                if let Some(d) = marker(v, "$date").and_then(|d| d.as_str()) {
                    if d == "Invalid" {
                        out.push_str("null");
                    } else if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(d) {
                        out.push_str(
                            &serde_json::to_string(
                                &dt.with_timezone(&chrono::Utc)
                                    .format("%Y-%m-%dT%H:%M:%S%.3fZ")
                                    .to_string(),
                            )
                            .unwrap_or_default(),
                        );
                    } else {
                        out.push_str("null");
                    }
                    return Ok(());
                }
                if marker(v, "$map").is_some() || marker(v, "$set").is_some() {
                    out.push_str("{}");
                    return Ok(());
                }
                if let Some(arr) = marker(v, "$buffer").and_then(|b| b.as_array()) {
                    out.push_str("{\"type\":\"Buffer\",\"data\":[");
                    for (i, b) in arr.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        write_json(b, out)?;
                    }
                    out.push_str("]}");
                    return Ok(());
                }
                if let Some(n) = js_bridge::js::as_number(v) {
                    if n.is_finite() {
                        out.push_str(&js_bridge::js::number_to_string(n));
                    } else {
                        out.push_str("null");
                    }
                    return Ok(());
                }
                if let Some(s) = js_bridge::js::string_units(v) {
                    out.push_str(
                        &serde_json::to_string(&String::from_utf16_lossy(&s)).unwrap_or_default(),
                    );
                    return Ok(());
                }
            }
            out.push('{');
            let mut first = true;
            for (k, val) in o {
                if is_undef(val) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                write_json(val, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

/// `JSON.stringify(v)`; `undefined` result → JS `undefined` (template prints
/// the literal text "undefined").
fn js_json_stringify(v: &Value) -> Result<Option<String>, String> {
    if is_undef(v) {
        return Ok(None);
    }
    let mut out = String::new();
    write_json(v, &mut out)?;
    Ok(Some(out))
}

/// Port of `sseChunk` (`sse.js:1`).
pub fn sse_chunk(data: Value) -> Result<Value, String> {
    let json = match js_json_stringify(&data)? {
        Some(s) => s,
        None => "undefined".to_string(), // `${undefined}` in the template
    };
    Ok(Value::String(format!("data: {json}\n\n")))
}

/// Port of `chatChunkSse` (`sse.js:6`).
///
/// `{ id, created, model, delta, finishReason = null }` — no `= {}` default,
/// so `undefined`/`null` args throw the plain (non-intermediate) V8 form.
pub fn chat_chunk_sse(arg0: Value) -> Result<Value, String> {
    let props = match &arg0 {
        Value::Null => {
            return Err(
                "TypeError: Cannot destructure property 'id' of 'object null' as it is null."
                    .into(),
            );
        }
        v if is_undef(v) => {
            return Err(
                "TypeError: Cannot destructure property 'id' of 'undefined' as it is undefined."
                    .into(),
            );
        }
        Value::Object(o) => o.clone(),
        _ => Map::new(),
    };
    let prop = |k: &str| props.get(k).cloned().unwrap_or_else(js_bridge::js::undefined);
    // `finishReason = null` default applies only to `undefined`.
    let finish_reason = {
        let v = prop("finishReason");
        if is_undef(&v) { Value::Null } else { v }
    };

    // JS literal order: { index: 0, delta, finish_reason }
    let mut choice = Map::new();
    choice.insert("index".into(), Value::from(0));
    choice.insert("delta".into(), prop("delta"));
    choice.insert("finish_reason".into(), finish_reason);

    // JS literal order: { id, object, created, model, choices }
    let mut root = Map::new();
    root.insert("id".into(), prop("id"));
    root.insert(
        "object".into(),
        Value::String("chat.completion.chunk".into()),
    );
    root.insert("created".into(), prop("created"));
    root.insert("model".into(), prop("model"));
    root.insert("choices".into(), Value::Array(vec![Value::Object(choice)]));

    sse_chunk(Value::Object(root))
}
