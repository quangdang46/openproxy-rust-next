//! The Rust port of `rust/executors-codex-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

use js_bridge::js;
use js_bridge::utf16;
/// `cx` (codex) registry model ids whose entries carry `responsesLite: true`,
/// generated from `getProviderModels("cx")` at record time
/// (`open-sse/providers/registry/codex.js` via `withCodexReviewModels` +
/// `normalizeModel`). `isCodexResponsesLiteModel` is a `.some(id === baseId &&
/// responsesLite === true)` — equivalent to membership in this set.
const RESPONSES_LITE_IDS: &[&str] = &[
    "gpt-6.1-sol",
    "gpt-6.1-terra",
    "gpt-6-sol",
    "gpt-6-sol[1m]",
    "gpt-6-luna",
    "gpt-6-luna[1m]",
];

static SERVER_ID_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^(rs|fc|resp|msg)_").expect("valid regex"));

static TRAILING_PAREN_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\([^()]+\)\s*$").expect("valid regex"));

static CAPACITY_PATTERN: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)Selected model is at capacity\. Please try a different model\.")
        .expect("valid regex")
});

const CODEX_MODEL_CAPACITY_MESSAGE: &str =
    "Selected model is at capacity. Please try a different model.";

// JS `typeof v === "object"` for plain JSON values (arrays included).
fn js_typeof_object(v: &Value) -> bool {
    matches!(v, Value::Object(_) | Value::Array(_))
}

/// `JSON.parse(JSON.stringify(v))` — the clone the oracle wrappers apply to
/// `body` before mutating. Transport markers collapse to their JS meaning
/// (`$undefined` drops object props / nulls array slots, `$num` NaN → null,
/// `$utf16` → real string, …) via `js_stringify`.
fn json_clone(v: &Value) -> Result<Value, String> {
    match js::js_stringify(v)? {
        Some(text) => serde_json::from_str(&text).map_err(|e| format!("SyntaxError: {e}")),
        // JSON.stringify(undefined) === undefined → JSON.parse throws, but the
        // wrappers guard `body === undefined` first, so this is unreachable
        // for real inputs; kept total anyway.
        None => Ok(js::undefined()),
    }
}

/// `obj[key]` where `obj` is a post-clone plain JSON value. `null`/`undefined`
/// throw the V8 TypeError; primitives box and yield `undefined`.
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

fn prop_or_type_error_mut<'a>(
    obj: &'a mut Value,
    key: &str,
) -> Result<Option<&'a mut Value>, String> {
    if js::is_undef(obj) {
        return Err(format!(
            "Cannot read properties of undefined (reading '{key}')"
        ));
    }
    match obj {
        Value::Object(o) => Ok(o.get_mut(key)),
        Value::Null => Err(format!("Cannot read properties of null (reading '{key}')")),
        _ => Ok(None),
    }
}

/// Whether a JS string value starts with an ASCII literal (`startsWith`).
fn js_starts_with(v: &Value, prefix: &str) -> bool {
    match js::string_units(v) {
        Some(units) => {
            let p = prefix.encode_utf16().collect::<Vec<u16>>();
            units.len() >= p.len() && units[..p.len()] == p[..]
        }
        None => false,
    }
}

/// `Object.values(v)` iteration order for a plain object: canonical array-index
/// keys ascending first, then remaining keys in insertion order.
fn object_values_js_order(map: &Map<String, Value>) -> Vec<&Value> {
    let mut indexed: Vec<(u64, &String, &Value)> = Vec::new();
    let mut rest: Vec<(&String, &Value)> = Vec::new();
    for (k, val) in map {
        match js::is_array_index_key(k) {
            Some(n) => indexed.push((n, k, val)),
            None => rest.push((k, val)),
        }
    }
    indexed.sort_by_key(|(n, _, _)| *n);
    indexed
        .into_iter()
        .map(|(_, _, v)| v)
        .chain(rest.into_iter().map(|(_, v)| v))
        .collect()
}

// ─── isCodexResponsesLiteModel ───────────────────────────────────────────────

/// Port of `isCodexResponsesLiteModel` (`oracle.mjs`): `String(model || "")`
/// with the trailing `(...)` suffix stripped, then membership in the `cx`
/// `responsesLite` id set.
pub fn is_codex_responses_lite_model(model: Value) -> Result<Value, String> {
    let s = if js::js_truthy(&model) {
        js::js_to_string(&model)
    } else {
        String::new()
    };
    let base = TRAILING_PAREN_PATTERN.replace(&s, "");
    Ok(Value::Bool(RESPONSES_LITE_IDS.contains(&base.as_ref())))
}

// ─── convertSystemToDeveloperRole ────────────────────────────────────────────

/// Port of `convertSystemToDeveloperRole` (`oracle.mjs` wrapper): clone `body`
/// via `JSON.parse(JSON.stringify(body))`, run the verbatim helper on the
/// clone, return the clone.
pub fn convert_system_to_developer_role(body: Value) -> Result<Value, String> {
    let mut clone = if js::is_undef(&body) {
        js::undefined()
    } else {
        json_clone(&body)?
    };
    convert_system_inner(&mut clone)?;
    Ok(clone)
}

/// `_convertSystemToDeveloperRole` — verbatim port.
fn convert_system_inner(body: &mut Value) -> Result<(), String> {
    let input = prop_or_type_error_mut(body, "input")?;
    let Some(arr) = input.and_then(|v| v.as_array_mut()) else {
        return Ok(());
    };
    for item in arr.iter_mut() {
        // `!item || typeof item !== "object" || Array.isArray(item)` → skip.
        if !js_typeof_object(item) || item.as_array().is_some() || js::is_undef(item) {
            continue;
        }
        // `item.role === "system" && (!item.type || item.type === "message")`
        let role_is_system = js::strict_eq_str(prop_or_type_error(item, "role")?, "system");
        if !role_is_system {
            continue;
        }
        let type_v = prop_or_type_error(item, "type")?;
        let type_missing_or_falsy = match type_v {
            None => true,
            Some(v) => !js::js_truthy(v),
        };
        let type_is_message = js::strict_eq_str(type_v, "message");
        if (type_missing_or_falsy || type_is_message)
            && let Value::Object(o) = item
        {
            o.insert("role".to_string(), json!("developer"));
        }
    }
    Ok(())
}

// ─── stripStoredItemReferences ───────────────────────────────────────────────

/// Port of `stripStoredItemReferences` (`oracle.mjs` wrapper).
pub fn strip_stored_item_references(
    body: Value,
    preserve_lite_prefix: Option<bool>,
) -> Result<Value, String> {
    let mut clone = if js::is_undef(&body) {
        js::undefined()
    } else {
        json_clone(&body)?
    };
    strip_stored_inner(&mut clone, preserve_lite_prefix.unwrap_or(false))?;
    Ok(clone)
}

fn strip_stored_inner(body: &mut Value, preserve_lite_prefix: bool) -> Result<(), String> {
    let input = prop_or_type_error_mut(body, "input")?;
    let Some(arr) = input.and_then(|v| v.as_array()) else {
        return Ok(());
    };
    if arr.is_empty() {
        // still reassigns `body.input = body.input.filter(...)` — same value,
        // no observable difference.
        return Ok(());
    }
    let mut kept: Vec<Value> = Vec::with_capacity(arr.len());
    for item in arr.iter() {
        // `typeof item === "string" && SERVER_ID_PATTERN.test(item)` → drop.
        if let Some(units) = js::string_units(item) {
            let text = String::from_utf16_lossy(&units);
            if SERVER_ID_PATTERN.is_match(&text) {
                continue;
            }
            kept.push(item.clone());
            continue;
        }
        // `item && typeof item === "object" && !Array.isArray(item)`
        if js_typeof_object(item)
            && item.as_array().is_none()
            && !js::is_undef(item)
            && let Value::Object(o) = item
        {
            if js::strict_eq_str(o.get("type"), "item_reference") {
                continue;
            }
            let mut cloned_item = item.clone();
            if let Value::Object(io) = &mut cloned_item
                && let Some(id) = io.get("id")
                && js::js_is_string(id)
            {
                let id_units = js::string_units(id).unwrap_or_default();
                let id_text = String::from_utf16_lossy(&id_units);
                if SERVER_ID_PATTERN.is_match(&id_text) {
                    let keep = preserve_lite_prefix
                        && js::strict_eq_str(io.get("role"), "developer")
                        && js_starts_with(id, "msg_");
                    if !keep {
                        io.remove("id");
                    }
                }
            }
            kept.push(cloned_item);
            continue;
        }
        kept.push(item.clone());
    }
    if let Value::Object(o) = body {
        o.insert("input".to_string(), Value::Array(kept));
    }
    Ok(())
}

// ─── normalizeCodexTools ─────────────────────────────────────────────────────

const CODEX_HOSTED_TOOL_TYPES: &[&str] = &[
    "image_generation",
    "web_search",
    "web_search_preview",
    "file_search",
    "computer",
    "computer_use_preview",
    "code_interpreter",
    "mcp",
    "local_shell",
    "tool_search",
];

/// `typeof st?.name === "string" ? st.name.trim().slice(0, 128) : ""`
fn subtool_name(st: &Value) -> String {
    let name = match st {
        Value::Object(o) if !js::is_undef(st) => o.get("name"),
        Value::Null => None,
        v if js::is_undef(v) => None,
        _ => None,
    };
    match name {
        Some(n) if js::js_is_string(n) => {
            let units = js::string_units(n).unwrap_or_default();
            let text = String::from_utf16_lossy(&units);
            let trimmed = js::js_trim(&text).to_string();
            // `.slice(0, 128)` counts UTF-16 code units.
            utf16::slice(&trimmed.encode_utf16().collect::<Vec<u16>>(), 0, 128)
        }
        _ => String::new(),
    }
}

/// `st?.parameters && typeof st.parameters === "object"` — truthy object or
/// array (JS `typeof [] === "object"`; `null` is falsy).
fn subtool_parameters_mut(st: &mut Value) -> Option<&mut Value> {
    if js::is_undef(st) {
        return None;
    }
    let Value::Object(o) = st else {
        return None;
    };
    let p = o.get_mut("parameters")?;
    if js::js_truthy(p) && js_typeof_object(p) {
        Some(p)
    } else {
        None
    }
}

/// Port of `normalizeCodexTools` (`oracle.mjs` wrapper).
pub fn normalize_codex_tools(body: Value) -> Result<Value, String> {
    let mut clone = if js::is_undef(&body) {
        js::undefined()
    } else {
        json_clone(&body)?
    };
    normalize_tools_inner(&mut clone)?;
    Ok(clone)
}

fn normalize_tools_inner(body: &mut Value) -> Result<(), String> {
    let tools = prop_or_type_error_mut(body, "tools")?;
    let Some(tools_arr) = tools.and_then(|v| v.as_array_mut()) else {
        return Ok(());
    };

    let mut valid_names: HashSet<String> = HashSet::new();
    let mut kept: Vec<Value> = Vec::with_capacity(tools_arr.len());

    for tool in tools_arr.iter_mut() {
        // `!tool || typeof tool !== "object" || Array.isArray(tool)` → drop.
        if !js_typeof_object(tool) || tool.as_array().is_some() || js::is_undef(tool) {
            continue;
        }
        let type_text = match prop_or_type_error(tool, "type")? {
            Some(t) if js::js_is_string(t) => js::string_text(t).unwrap_or_default(),
            _ => String::new(),
        };

        if type_text == "namespace" {
            if let Some(subs) =
                prop_or_type_error_mut(tool, "tools")?.and_then(|v| v.as_array_mut())
            {
                for st in subs.iter_mut() {
                    let n = subtool_name(st);
                    if !n.is_empty() {
                        valid_names.insert(n);
                    }
                    if let Some(p) = subtool_parameters_mut(st) {
                        let stripped =
                            codextoolschema_rs::strip_codex_unsupported_patterns(p).schema;
                        *p = stripped;
                    }
                }
            }
            kept.push(tool.clone());
            continue;
        }

        if type_text != "function" {
            if type_text == "custom" {
                kept.push(tool.clone());
                continue;
            }
            let fn_truthy = prop_or_type_error(tool, "function")?.is_some_and(js::js_truthy);
            let name_is_string = prop_or_type_error(tool, "name")?.is_some_and(js::js_is_string);
            if type_text.is_empty() || fn_truthy || name_is_string {
                continue;
            }
            if CODEX_HOSTED_TOOL_TYPES.contains(&type_text.as_str()) {
                kept.push(tool.clone());
            }
            continue;
        }

        // type === "function" — flatten Chat-Completions shape.
        let fn_obj = match prop_or_type_error(tool, "function")? {
            Some(f)
                if js_typeof_object(f)
                    && f.as_array().is_none()
                    && !js::is_undef(f)
                    && js::js_truthy(f) =>
            {
                Some(f.clone())
            }
            _ => None,
        };
        let raw_name = match prop_or_type_error(tool, "name")? {
            Some(n) if js::js_is_string(n) => js::string_text(n).unwrap_or_default(),
            _ => match fn_obj
                .as_ref()
                .and_then(|f| f.as_object())
                .and_then(|o| o.get("name"))
            {
                Some(n) if js::js_is_string(n) => js::string_text(n).unwrap_or_default(),
                _ => String::new(),
            },
        };
        let name = js::js_trim(&raw_name).to_string();
        if name.is_empty() {
            continue;
        }
        let description = match prop_or_type_error(tool, "description")? {
            Some(d) if js::js_is_string(d) => js::string_text(d).unwrap_or_default(),
            _ => match fn_obj
                .as_ref()
                .and_then(|f| f.as_object())
                .and_then(|o| o.get("description"))
            {
                Some(d) if js::js_is_string(d) => js::string_text(d).unwrap_or_default(),
                _ => String::new(),
            },
        };
        let parameters = {
            let tp = prop_or_type_error(tool, "parameters")?;
            let tp_ok = tp
                .is_some_and(|p| js::js_truthy(p) && js_typeof_object(p) && p.as_array().is_none());
            if tp_ok {
                tp.cloned().unwrap_or(Value::Null)
            } else {
                let fp = fn_obj
                    .as_ref()
                    .and_then(|f| f.as_object())
                    .and_then(|o| o.get("parameters"));
                match fp {
                    Some(p)
                        if js::js_truthy(p) && js_typeof_object(p) && p.as_array().is_none() =>
                    {
                        p.clone()
                    }
                    _ => json!({ "type": "object", "properties": {} }),
                }
            }
        };
        let strict = match prop_or_type_error(tool, "strict")? {
            Some(s) if matches!(s, Value::Bool(_)) => s.clone(),
            _ => fn_obj
                .as_ref()
                .and_then(|f| f.as_object())
                .and_then(|o| o.get("strict"))
                .cloned()
                .unwrap_or(Value::Null),
        };

        // `for (const k of Object.keys(tool)) delete tool[k]` then rebuild.
        let stripped_params =
            codextoolschema_rs::strip_codex_unsupported_patterns(&parameters).schema;
        let mut new_tool = Map::new();
        new_tool.insert("type".to_string(), json!("function"));
        new_tool.insert("name".to_string(), Value::String(js_slice0_str(&name, 128)));
        if js::js_truthy(&Value::String(description.clone())) {
            new_tool.insert("description".to_string(), Value::String(description));
        }
        new_tool.insert("parameters".to_string(), stripped_params);
        if let Value::Bool(b) = strict {
            new_tool.insert("strict".to_string(), Value::Bool(b));
        }
        kept.push(Value::Object(new_tool));
        valid_names.insert(name);
    }

    // `body.tools = body.tools.filter(...)`
    if let Value::Object(o) = body {
        o.insert("tools".to_string(), Value::Array(kept));
    }

    // Drop tool_choice if it references an unknown function name.
    let tc = prop_or_type_error(body, "tool_choice")?;
    let drop_tc = match tc {
        Some(t)
            if js::js_truthy(t)
                && js_typeof_object(t)
                && t.as_array().is_none()
                && !js::is_undef(t) =>
        {
            if let Value::Object(to) = t {
                if js::strict_eq_str(to.get("type"), "function") {
                    let n = match to.get("name") {
                        Some(nm) if js::js_is_string(nm) => {
                            js::js_trim(&js::string_text(nm).unwrap_or_default()).to_string()
                        }
                        _ => String::new(),
                    };
                    n.is_empty() || !valid_names.contains(&n)
                } else {
                    false
                }
            } else {
                false
            }
        }
        _ => false,
    };
    if drop_tc && let Value::Object(o) = body {
        o.remove("tool_choice");
    }
    Ok(())
}

/// `.slice(0, n)` on an already-Rust string (names were trimmed in JS-land).
fn js_slice0_str(s: &str, n: usize) -> String {
    utf16::slice(&s.encode_utf16().collect::<Vec<u16>>(), 0, n)
}

// ─── findNestedMessage ───────────────────────────────────────────────────────

/// Port of `findNestedMessage` (`oracle.mjs`).
pub fn find_nested_message(value: Value, depth: Option<f64>) -> Result<Value, String> {
    let d = depth.unwrap_or(0.0);
    Ok(match find_nested_inner(&value, d)? {
        Some(s) => Value::String(s),
        None => Value::Null,
    })
}

fn find_nested_inner(value: &Value, depth: f64) -> Result<Option<String>, String> {
    if !js::js_truthy(value) || depth > 6.0 || js::js_is_string(value) {
        return Ok(None);
    }
    if let Value::Array(items) = value {
        for item in items {
            if let Some(found) = find_nested_inner(item, depth + 1.0)? {
                return Ok(Some(found));
            }
        }
        return Ok(None);
    }
    if !js_typeof_object(value) {
        return Ok(None);
    }
    // Transport markers for non-plain JS types have no enumerable own
    // properties that `findNestedMessage` reads (Map/Set/Date → `Object.values`
    // is `[]`; TypedArray/Buffer → indexed numbers only).
    if let Value::Object(o) = value
        && o.len() == 1
    {
        for k in [
            "$map", "$set", "$date", "$bigint", "$bytes", "$buffer", "$num",
        ] {
            if o.contains_key(k) {
                return Ok(None);
            }
        }
    }
    if let Value::Object(o) = value {
        if let Some(m) = o.get("message")
            && js::js_is_string(m)
        {
            let text = js::string_text(m).unwrap_or_default();
            if !js::js_trim(&text).is_empty() {
                return Ok(Some(text));
            }
        }
        // `value.error?.message`
        if let Some(err) = o.get("error")
            && js_typeof_object(err)
            && !err.as_array().is_some()
            && let Value::Object(eo) = err
            && let Some(m) = eo.get("message")
            && js::js_is_string(m)
        {
            let text = js::string_text(m).unwrap_or_default();
            if !js::js_trim(&text).is_empty() {
                return Ok(Some(text));
            }
        }
        // `value.response?.error?.message`
        if let Some(resp) = o.get("response")
            && js_typeof_object(resp)
            && resp.as_array().is_none()
            && let Value::Object(ro) = resp
            && let Some(err) = ro.get("error")
            && js_typeof_object(err)
            && err.as_array().is_none()
            && let Value::Object(eo) = err
            && let Some(m) = eo.get("message")
            && js::js_is_string(m)
        {
            let text = js::string_text(m).unwrap_or_default();
            if !js::js_trim(&text).is_empty() {
                return Ok(Some(text));
            }
        }
        for child in object_values_js_order(o) {
            if let Some(found) = find_nested_inner(child, depth + 1.0)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}

// ─── extractSseErrorMessage ──────────────────────────────────────────────────

/// Port of `extractSseErrorMessage` (`oracle.mjs`).
pub fn extract_sse_error_message(text: Value, fallback: Value) -> Result<Value, String> {
    // `text?.match(/Selected model is at capacity…/i)?.[0]`
    if !js::is_undef(&text) && !matches!(text, Value::Null) {
        if js::js_is_string(&text) {
            let s = js::string_text(&text).unwrap_or_default();
            if let Some(m) = CAPACITY_PATTERN.find(&s) {
                return Ok(Value::String(m.as_str().to_string()));
            }
        } else {
            return Err("text?.match is not a function".into());
        }
    }

    // `String(text || "").split(/\r?\n/)` — split on `\n`; a `\r` immediately
    // before a `\n` belongs to the separator, a trailing `\r` on the last
    // piece does not.
    let joined = if js::js_truthy(&text) {
        js::js_to_string(&text)
    } else {
        String::new()
    };
    let pieces: Vec<&str> = joined.split('\n').collect();
    for (i, &piece) in pieces.iter().enumerate() {
        let line = if i + 1 < pieces.len() {
            piece.strip_suffix('\r').unwrap_or(piece)
        } else {
            piece
        };
        if !line.starts_with("data:") {
            continue;
        }
        let data = js::js_trim(&line[5..]).to_string();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Value>(&data)
            && let Some(msg) = find_nested_inner(&parsed, 0.0)?
        {
            return Ok(Value::String(msg));
        }
    }

    // `fallback || CODEX_MODEL_CAPACITY_MESSAGE`
    if js::js_truthy(&fallback) {
        Ok(fallback)
    } else {
        Ok(Value::String(CODEX_MODEL_CAPACITY_MESSAGE.to_string()))
    }
}
