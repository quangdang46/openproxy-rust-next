//! The Rust port of `rust/executors-grok-web-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::sync::LazyLock;

use js_bridge::js;
static ASPECT_RATIO_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^\d{1,2}:\d{1,2}$").expect("valid regex"));

static MP4_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"(?i)\.mp4(\?|#|$)").expect("valid regex"));

// ─── buildGrokVideoPayload ───────────────────────────────────────────────────

/// Port of `buildGrokVideoPayload` (`oracle.mjs`): destructures
/// `{ prompt, size, duration }` (primitives box to `undefined` props; `null`/
/// `undefined` throw the V8 destructure TypeError).
pub fn build_grok_video_payload(arg0: Value) -> Result<Value, String> {
    // Object destructuring: `null`/`undefined` throw the V8 TypeError;
    // primitives and arrays box to objects with no own props → all `undefined`.
    if matches!(arg0, Value::Null) {
        return Err("Cannot destructure property 'prompt' of 'object null' as it is null.".into());
    }
    if js::is_undef(&arg0) {
        return Err(
            "Cannot destructure property 'prompt' of 'undefined' as it is undefined.".into(),
        );
    }
    let prompt = arg_prop(&arg0, "prompt")
        .cloned()
        .unwrap_or_else(js::undefined);
    let size = arg_prop(&arg0, "size")
        .cloned()
        .unwrap_or_else(js::undefined);
    let duration = arg_prop(&arg0, "duration")
        .cloned()
        .unwrap_or_else(js::undefined);

    // `aspectRatio = /^\d{1,2}:\d{1,2}$/.test(String(size || "")) ? String(size) : "16:9"`
    let size_string = if js::js_truthy(&size) {
        js::js_to_string(&size)
    } else {
        String::new()
    };
    let aspect_ratio = if ASPECT_RATIO_PATTERN.is_match(&size_string) {
        js::js_to_string(&size)
    } else {
        "16:9".to_string()
    };

    // `duration: Number.isFinite(Number(duration)) && Number(duration) > 0 ? Number(duration) : 6`
    let dur_num = js::to_number(&duration);
    let duration_out = if dur_num.is_finite() && dur_num > 0.0 {
        dur_num
    } else {
        6.0
    };

    let mut text_to_video = Map::new();
    text_to_video.insert("prompt".to_string(), prompt.clone());
    text_to_video.insert("aspectRatio".to_string(), json!(aspect_ratio));
    text_to_video.insert("duration".to_string(), js::number(duration_out));
    text_to_video.insert("resolutionName".to_string(), json!("480p"));

    let mut media_gen_input = Map::new();
    media_gen_input.insert("textToVideo".to_string(), Value::Object(text_to_video));

    let mut model_config_override = Map::new();
    model_config_override.insert("modelMap".to_string(), json!({}));
    let mut response_metadata = Map::new();
    response_metadata.insert("experiments".to_string(), json!([]));
    response_metadata.insert(
        "modelConfigOverride".to_string(),
        Value::Object(model_config_override),
    );

    let mut out = Map::new();
    out.insert("modelName".to_string(), json!("imagine-video-gen"));
    out.insert(
        "message".to_string(),
        json!(format!(
            "{} --mode=custom",
            js::js_to_string_opt(Some(&prompt))
        )),
    );
    out.insert("enableImageStreaming".to_string(), json!(true));
    out.insert("enableSideBySide".to_string(), json!(true));
    out.insert("sendFinalMetadata".to_string(), json!(true));
    out.insert(
        "responseMetadata".to_string(),
        Value::Object(response_metadata),
    );
    out.insert("mediaGenInput".to_string(), Value::Object(media_gen_input));
    out.insert("kind".to_string(), json!("CONVERSATION_KIND_IMAGINE"));
    Ok(Value::Object(out))
}

fn arg_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) if !js::is_undef(v) => o.get(key),
        _ => None,
    }
}

// ─── findGrokVideoUrl ────────────────────────────────────────────────────────

/// Port of `findGrokVideoUrl` (`oracle.mjs`).
pub fn find_grok_video_url(text: Value) -> Result<Value, String> {
    // `String(text)` — `undefined` → "undefined" (js_to_string has no case for
    // the marker and would say "[object Object]").
    let s = if js::is_undef(&text) {
        "undefined".to_string()
    } else {
        js::js_to_string(&text)
    };
    let mut found: Vec<String> = Vec::new();
    for line in s.split('\n') {
        let trimmed = js::js_trim(line);
        if !trimmed.starts_with('{') {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
            visit_grok(&parsed, &mut found);
        }
    }
    Ok(found
        .last()
        .map(|s| Value::String(s.clone()))
        .unwrap_or(Value::Null))
}

fn visit_grok(value: &Value, found: &mut Vec<String>) {
    if found.len() > 8 {
        return;
    }
    match value {
        Value::String(s) => {
            if MP4_PATTERN.is_match(s) {
                found.push(s.clone());
                return;
            }
            let trimmed = js::js_trim(s);
            if (trimmed.starts_with('{') || trimmed.starts_with('['))
                && let Ok(parsed) = serde_json::from_str::<Value>(trimmed)
            {
                visit_grok(&parsed, found);
            }
        }
        Value::Array(items) => {
            for item in items {
                visit_grok(item, found);
            }
        }
        Value::Object(o) => {
            // `Object.values` order: array-index keys first, then insertion.
            let mut indexed: Vec<(u64, &Value)> = Vec::new();
            let mut rest: Vec<&Value> = Vec::new();
            for (k, v) in o {
                match js::is_array_index_key(k) {
                    Some(n) => indexed.push((n, v)),
                    None => rest.push(v),
                }
            }
            indexed.sort_by_key(|(n, _)| *n);
            for (_, v) in indexed
                .into_iter()
                .chain(rest.into_iter().map(|v| (u64::MAX, v)))
            {
                visit_grok(v, found);
            }
        }
        _ => {}
    }
}

// ─── parseOpenAIMessages ─────────────────────────────────────────────────────

/// Port of `parseOpenAIMessages` (`oracle.mjs`).
pub fn parse_open_ai_messages(messages: Value) -> Result<Value, String> {
    let items = js::js_iterate(&messages)?;
    let mut extracted: Vec<(String, String)> = Vec::new();
    for msg in &items {
        // `msg.role` — null/undefined throw the V8 TypeError.
        let role_prop = prop_or_type_error(msg, "role")?;
        let role_raw = match role_prop {
            Some(r) if js::js_truthy(r) => js::js_to_string(r),
            _ => "user".to_string(),
        };
        let role = if role_raw == "developer" {
            "system".to_string()
        } else {
            role_raw
        };

        let content_prop = prop_or_type_error(msg, "content")?;
        let mut content = String::new();
        if let Some(c) = content_prop {
            if js::js_is_string(c) {
                content = js::string_text(c).unwrap_or_default();
            } else if let Value::Array(parts_arr) = c {
                let mut parts: Vec<String> = Vec::new();
                for part in parts_arr {
                    // `c.type === "text"` — null/undefined elements throw.
                    let t = prop_or_type_error(part, "type")?;
                    if js::strict_eq_str(t, "text") {
                        let txt = prop_or_type_error(part, "text")?;
                        let s = match txt {
                            Some(v) if js::js_truthy(v) => js::js_to_string(v),
                            _ => String::new(),
                        };
                        parts.push(s);
                    }
                }
                content = parts.join(" ");
            }
        }
        if js::js_trim(&content).is_empty() {
            continue;
        }
        extracted.push((role, content));
    }

    let mut last_user_idx: i64 = -1;
    for (i, (role, _)) in extracted.iter().enumerate().rev() {
        if role == "user" {
            last_user_idx = i as i64;
            break;
        }
    }

    let mut parts: Vec<String> = Vec::with_capacity(extracted.len());
    for (i, (role, text)) in extracted.iter().enumerate() {
        if i as i64 == last_user_idx {
            parts.push(text.clone());
        } else {
            parts.push(format!("{role}: {text}"));
        }
    }
    Ok(Value::String(parts.join("\n\n")))
}

/// `obj[key]` on a JS value: `null`/`undefined` throw the V8 TypeError,
/// primitives yield `undefined`.
fn prop_or_type_error<'a>(obj: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match obj {
        Value::Object(o) if !js::is_undef(obj) => Ok(o.get(key)),
        Value::Null => Err(format!("Cannot read properties of null (reading '{key}')")),
        v if js::is_undef(v) => Err(format!(
            "Cannot read properties of undefined (reading '{key}')"
        )),
        _ => Ok(None),
    }
}
