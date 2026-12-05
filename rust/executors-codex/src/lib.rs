//! Codex executor helpers — real Rust port of the pure, deterministic surface
//! of 9router `open-sse/executors/codex.js`, recorded via
//! `rust/executors-codex/oracle.mjs` (see `rust-anything.json`).
//!
//! The typed API (default build) is:
//! - [`is_codex_responses_lite_model`] — the `cx` registry `responsesLite`
//!   six-id set (source: `open-sse/providers/registry/codex.js:56-63`),
//!   after the JS `String(model || "")` + trailing-`(…)` strip.
//! - [`convert_system_to_developer_role`] / [`strip_stored_item_references`] /
//!   [`normalize_codex_tools`] — the three mutating body helpers
//!   (`codex.js:48-126`, called at `codex.js:443-468`), exposed as
//!   clone-and-transform functions over `serde_json::Value`.
//! - [`find_nested_message`] / [`extract_sse_error_message`] — the nested
//!   error-message search (`codex.js:154-170`) and SSE error extraction
//!   (`codex.js:181-201`).
//!
//! The three body helpers mutate in place in JS and return `undefined`; the
//! oracle wraps each in `JSON.parse(JSON.stringify(body))` and returns the
//! clone (`oracle.mjs:140-155`, documented in
//! `docs/migration/incoming/executors-codex.md:7-18`). The typed API keeps
//! that observable contract: `&Value` in, owned `Value` out. An absent body
//! maps to JS `undefined` (`None` input → `Option<Value>` output); a JSON
//! `null` body throws the recorded V8 property-read TypeError.
//!
//! `serde_json::Value` remains the main boundary type: request bodies are
//! arbitrary provider JSON, and every field the helpers read is a JS value
//! with `??`/truthiness/`String()` coercion. Outputs are typed where the
//! behavior yields a fixed shape:
//! - `StripResult { input }` carries the filtered `input` array of
//!   [`strip_stored_item_references`].
//! - `ToolNormalization { tools, tool_choice }` carries the rebuilt tool list
//!   and the pruned `tool_choice` of [`normalize_codex_tools`]; `to_value()`
//!   applies the original key order/omission.
//! - `ErrorMessage` is `Option<String>` for both message finders.
//!
//! The `CodexExecutor` class, `codexSseErrorResponse`, cache-session lookup,
//! reasoning-effort normalization, SSE retry/fetch and the request-body
//! assembly stay JS (`docs/migration/incoming/executors-codex.md:33-43`);
//! they are not part of the recorded oracle and have no Rust API here.
//!
//! Recorded-case coverage: `tests/recorded.rs` replays all 351 cases in
//! `cases.jsonl` (including the recorded V8 errors and JS-type coercions);
//! `tests/unit.rs` adds typed behavior tests for paths the corpus does not
//! produce (flattened tools, stored-item filtering, nested messages, SSE
//! lines).
//!
//! ## Documented divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, `{"$utf16":…}`,
//!   …) are rust-anything transport artifacts. The typed API treats them as
//!   ordinary JSON where reached; marker `depth` values for
//!   `find_nested_message` are decoded to their JS number in the replay
//!   harness (infinite/NaN fail the `depth > 6` / recursion gates exactly as
//!   in the original). Custom `toString`/`valueOf` coercion is
//!   unrepresentable.
//! - **`model`/`text` are `&str` plus an `Option<&Value>` body edge.** The
//!   recorded non-string cases are replayed through a `String()`-coercion
//!   harness in `tests/recorded.rs`; the real API cannot be handed arbitrary
//!   JS objects as strings.
//! - **`Option<f64>` depth** uses `None` for JS `undefined`, so the default
//!   `0` is applied by the caller; non-finite values follow JS comparison.
//! - **The catalog itself stays JS** — only the six `responsesLite` ids are
//!   embedded, mirroring the port's recorded snapshot of
//!   `getProviderModels("cx")`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/open-sse/executors/codex.js` keep
//! working during the JS→Rust transition. The scaffold is slated for
//! deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition module
// retains the scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

/// The six `cx` registry ids with `responsesLite: true`
/// (`open-sse/providers/registry/codex.js:56-63`).
pub const RESPONSES_LITE_IDS: &[&str] = &[
    "gpt-6.1-sol",
    "gpt-6.1-terra",
    "gpt-6-sol",
    "gpt-6-sol[1m]",
    "gpt-6-luna",
    "gpt-6-luna[1m]",
];

/// Server-generated item id prefixes Codex cannot resolve with `store=false`
/// (`oracle.mjs:28`).
pub const SERVER_ID_PREFIXES: &[&str] = &["rs_", "fc_", "resp_", "msg_"];

/// Hosted tool types Codex executes server-side (`oracle.mjs:31-35`).
pub const CODEX_HOSTED_TOOL_TYPES: &[&str] = &[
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

/// Responses-native freeform tool types passed through unchanged
/// (`oracle.mjs:38`).
pub const CODEX_PASSTHROUGH_TOOL_TYPES: &[&str] = &["custom"];

const CODEX_MODEL_CAPACITY_MESSAGE: &str =
    "Selected model is at capacity. Please try a different model.";

static TRAILING_PAREN_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\([^()]+\)\s*$").expect("valid regex"));

static CAPACITY_PATTERN: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)Selected model is at capacity\. Please try a different model\.")
        .expect("valid regex")
});

/// JS truthiness on plain JSON, including `-0`/`NaN` as falsy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj.key` — objects only; primitives yield JS `undefined`, `null` throws
/// the V8 property-read TypeError. Keeps `null` values (the `??` distinction
/// matters downstream).
fn prop<'a>(obj: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match obj {
        Value::Object(m) => Ok(m.get(key)),
        Value::Null => Err(format!("Cannot read properties of null (reading '{key}')")),
        Value::Array(_) | Value::String(_) | Value::Number(_) | Value::Bool(_) => Ok(None),
    }
}

/// JS `typeof v === "object"` for plain JSON values (arrays included).
fn is_js_object(v: &Value) -> bool {
    matches!(v, Value::Object(_) | Value::Array(_))
}

fn strict_eq_str(v: Option<&Value>, s: &str) -> bool {
    v.is_some_and(|v| v.as_str() == Some(s))
}

/// JS `String.prototype.trim` — WhiteSpace + LineTerminator + U+FEFF
/// (`js/9router/open-sse/executors/codex.js:84,100,122` rely on it via name
/// and tool_choice normalization).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// UTF-16 `.slice(0, 128)` on a JS string (`codex.js:84,109`).
fn js_slice0(s: &str, n: usize) -> String {
    let units = s.encode_utf16().collect::<Vec<u16>>();
    let end = n.min(units.len());
    String::from_utf16_lossy(&units[..end])
}

/// `str.startsWith` on a plain-JSON string value.
fn js_starts_with(v: &Value, prefix: &str) -> bool {
    v.as_str().is_some_and(|s| s.starts_with(prefix))
}

/// `Object.values(v)` iteration order: canonical array-index keys ascending,
/// then remaining keys in insertion order (serde_json `preserve_order`).
fn object_values_js_order(map: &Map<String, Value>) -> Vec<&Value> {
    let mut indexed: Vec<(u64, &Value)> = Vec::new();
    let mut rest: Vec<&Value> = Vec::new();
    for (k, v) in map {
        if let Some(i) = array_index_key(k) {
            indexed.push((i, v));
        } else {
            rest.push(v);
        }
    }
    indexed.sort_by_key(|(i, _)| *i);
    indexed.into_iter().map(|(_, v)| v).chain(rest).collect()
}

fn array_index_key(key: &str) -> Option<u64> {
    if key.is_empty() || key.len() > 10 || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    key.parse::<u64>().ok().filter(|i| *i < 4_294_967_295)
}

/// `JSON.parse(JSON.stringify(body))` — the clone the oracle wrappers apply
/// before running the mutating helper (`oracle.mjs:141,147,153`).
fn json_clone(body: &Value) -> Value {
    // Plain JSON round-trips through serde_json with `preserve_order`, which
    // matches the recorded corpus (marker-bearing bodies are decoded by the
    // replay harness before reaching this API).
    match serde_json::to_string(body) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|_| body.clone()),
        Err(_) => body.clone(),
    }
}

/// Whether `model` is a `responsesLite` `cx` model.
///
/// Port of `isCodexResponsesLiteModel` (`oracle.mjs:132-138`): JS
/// `String(model || "")`, then the trailing `\([^()]+\)\s*$` strip, then
/// membership in [`RESPONSES_LITE_IDS`].
pub fn is_codex_responses_lite_model(model: &str) -> bool {
    let base = TRAILING_PAREN_PATTERN.replace(model, "");
    RESPONSES_LITE_IDS.contains(&base.as_ref())
}

/// The three mutating body helpers share this clone-and-return boundary.
fn cloned_body(body: Option<&Value>) -> Option<Value> {
    body.map(json_clone)
}

/// Convert `role: "system"` message items in `body.input` to
/// `role: "developer"` (`codex.js:48-55`, `oracle.mjs:140-144`).
///
/// `None` models JS `undefined` (the wrapper short-circuit); a JSON `null`
/// body returns the recorded V8 TypeError.
pub fn convert_system_to_developer_role(
    body: Option<&Value>,
) -> Result<Option<Value>, String> {
    let Some(mut clone) = cloned_body(body) else {
        return Ok(None);
    };
    convert_system_inner(&mut clone)?;
    Ok(Some(clone))
}

fn convert_system_inner(body: &mut Value) -> Result<(), String> {
    let Some(input) = prop(body, "input")? else { return Ok(()); };
    let mut owned = input.clone();
    let Some(arr) = owned.as_array_mut() else {
        return Ok(());
    };
    for item in arr.iter_mut() {
        if !is_js_object(item) || item.is_array() || !js_truthy(item) {
            continue;
        }
        if !strict_eq_str(prop(item, "role")?, "system") {
            continue;
        }
        let type_v = prop(item, "type")?;
        let type_missing_or_falsy = type_v.is_none_or(|v| !js_truthy(v));
        if (type_missing_or_falsy || strict_eq_str(type_v, "message"))
            && let Value::Object(o) = item
        {
            o.insert("role".into(), json!("developer"));
        }
    }
    Ok(())
}

// `!item` on a plain-JSON value (`undefined` wire markers are decoded to
// JSON null by the replay harness).

/// Result of [`strip_stored_item_references`] before `to_value()`.
#[derive(Debug, Clone, PartialEq)]
pub struct StripResult {
    pub input: Value,
}

impl StripResult {
    /// The JS-shaped body: only the `input` member is assigned; all other
    /// body members stay as they were.
    pub fn to_value(&self) -> Value {
        self.input.clone()
    }
}

/// Strip server-generated item references from `body.input`
/// (`codex.js:57-69`, `oracle.mjs:146-150`).
///
/// `preserve_lite_prefix` models the optional boolean argument; `None`
/// means JS `undefined` (the default `false`). Strings matching
/// `^(rs|fc|resp|msg)_`, `item_reference` objects, and objects whose `id`
/// has a server prefix are dropped/have the `id` removed.
pub fn strip_stored_item_references(
    body: Option<&Value>,
    preserve_lite_prefix: Option<bool>,
) -> Result<Option<StripResult>, String> {
    let Some(mut clone) = cloned_body(body) else {
        return Ok(None);
    };
    let preserve = preserve_lite_prefix.unwrap_or(false);
    if let Some(arr) = prop(&clone, "input")?.and_then(|v| v.as_array()) {
        let kept: Vec<Value> = arr
            .iter()
            .filter_map(|item| {
                if let Some(s) = item.as_str() {
                    return (!has_server_prefix(s)).then(|| item.clone());
                }
                if let Value::Object(o) = item {
                    if strict_eq_str(o.get("type"), "item_reference") {
                        return None;
                    }
                    let mut cloned = item.clone();
                    if let Value::Object(co) = &mut cloned
                        && let Some(id) = co.get("id").and_then(|v| v.as_str())
                        && has_server_prefix(id)
                    {
                        let keep = preserve
                            && strict_eq_str(co.get("role"), "developer")
                            && id.starts_with("msg_");
                        if !keep {
                            co.remove("id");
                        }
                    }
                    return Some(cloned);
                }
                Some(item.clone())
            })
            .collect();
        if let Value::Object(o) = &mut clone {
            o.insert("input".into(), Value::Array(kept));
        }
    }
    Ok(Some(StripResult { input: clone }))
}

fn has_server_prefix(s: &str) -> bool {
    SERVER_ID_PREFIXES.iter().any(|p| s.starts_with(p))
}

/// Result of [`normalize_codex_tools`] before `to_value()`.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolNormalization {
    /// The rebuilt `tools` array, with unsupported schema patterns stripped.
    pub tools: Value,
    /// `tool_choice` when kept; `None` when dropped (JS `delete`).
    pub tool_choice: Option<Value>,
}

impl ToolNormalization {
    /// The JS-shaped body with `tools`/`tool_choice` assignments applied.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("tools".into(), self.tools.clone());
        if let Some(tc) = &self.tool_choice {
            m.insert("tool_choice".into(), tc.clone());
        }
        Value::Object(m)
    }
}

/// Flatten Chat-Completions tools to the Responses shape and drop unsupported
/// ones (`codex.js:72-126`, `oracle.mjs:152-156`).
///
/// `body` is the arbitrary request JSON; the typed output carries only the
/// two members this helper assigns. Unsupported `\p{…}` patterns are removed
/// by `codextoolschema-rs`, the Rust-backed equivalent of the JS dependency
/// (`docs/migration/incoming/executors-codex.md:15-18`).
pub fn normalize_codex_tools(
    body: Option<&Value>,
) -> Result<Option<ToolNormalization>, String> {
    let Some(mut clone) = cloned_body(body) else {
        return Ok(None);
    };
    let mut valid_names: HashSet<String> = HashSet::new();
    let mut kept: Vec<Value> = Vec::new();

    if let Some(tools) = prop(&clone, "tools")?.and_then(|v| v.as_array()) {
        for tool in tools {
            if !is_js_object(tool) || tool.is_array() || !js_truthy(tool) {
                continue;
            }
            let type_text = prop(tool, "type")?
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            if type_text == "namespace" {
                if let Some(subs) = prop(tool, "tools")?.and_then(|v| v.as_array()) {
                    let mut subs_owned: Vec<Value> = subs.to_vec();
                    let subs = &mut subs_owned;
                    for st in subs.iter_mut() {
                        let name = prop(st, "name")?
                            .and_then(|v| v.as_str())
                            .map(|n| js_slice0(js_trim(n), 128))
                            .unwrap_or_default();
                        if !name.is_empty() {
                            valid_names.insert(name);
                        }
                        if let Some(params) = prop(st, "parameters")?
                            && js_truthy(params)
                            && is_js_object(params)
                        {
                            let stripped = codextoolschema_rs::strip_codex_unsupported_patterns(
                                params,
                            )
                            .schema;
                            if let Value::Object(_) = &*st {
                                let mut owned = st.clone();
                                if let Value::Object(o) = &mut owned {
                                    o.insert("parameters".into(), stripped);
                                }
                                *st = owned;
                            }
                        }
                    }
                }
                kept.push(tool.clone());
                continue;
            }

            if type_text != "function" {
                if CODEX_PASSTHROUGH_TOOL_TYPES.contains(&type_text.as_str()) {
                    kept.push(tool.clone());
                    continue;
                }
                let fn_truthy = prop(tool, "function")?.is_some_and(js_truthy);
                let name_is_string = prop(tool, "name")?.is_some_and(|v| v.is_string());
                if type_text.is_empty() || fn_truthy || name_is_string {
                    continue;
                }
                if CODEX_HOSTED_TOOL_TYPES.contains(&type_text.as_str()) {
                    kept.push(tool.clone());
                }
                continue;
            }

            // `type === "function"` — flatten the embedded function object.
            let fn_obj = prop(tool, "function")?
                .filter(|f| is_js_object(f) && !f.is_array() && js_truthy(f));
            let raw_name = prop(tool, "name")?
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| {
                    fn_obj
                        .and_then(|f| prop(f, "name").ok().flatten())
                        .and_then(|v| v.as_str())
                        .map(str::to_string)
                })
                .unwrap_or_default();
            let name = js_trim(&raw_name).to_string();
            if name.is_empty() {
                continue;
            }
            let description = prop(tool, "description")?
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .or_else(|| {
                    fn_obj
                        .and_then(|f| prop(f, "description").ok().flatten())
                        .and_then(|v| v.as_str())
                        .map(str::to_string)
                })
                .unwrap_or_default();
            let parameters = prop(tool, "parameters")?
                .filter(|p| js_truthy(p) && is_js_object(p) && !p.is_array())
                .or_else(|| {
                    fn_obj
                        .and_then(|f| prop(f, "parameters").ok().flatten())
                        .filter(|p| js_truthy(p) && is_js_object(p) && !p.is_array())
                })
                .cloned()
                .unwrap_or_else(|| json!({"type": "object", "properties": {}}));
            let strict = prop(tool, "strict")?
                .filter(|v| v.is_boolean())
                .or_else(|| {
                    fn_obj
                        .and_then(|f| prop(f, "strict").ok().flatten())
                        .filter(|v| v.is_boolean())
                })
                .cloned();

            // `for (const k of Object.keys(tool)) delete tool[k]` then rebuild.
            let stripped =
                codextoolschema_rs::strip_codex_unsupported_patterns(&parameters).schema;
            let mut new_tool = Map::new();
            new_tool.insert("type".into(), json!("function"));
            new_tool.insert("name".into(), Value::String(js_slice0(&name, 128)));
            if !description.is_empty() {
                new_tool.insert("description".into(), Value::String(description));
            }
            new_tool.insert("parameters".into(), stripped);
            if let Some(s) = strict {
                new_tool.insert("strict".into(), s);
            }
            kept.push(Value::Object(new_tool));
            valid_names.insert(name);
        }
    }
    if let Value::Object(o) = &mut clone {
        o.insert("tools".into(), Value::Array(kept));
    }

    // Drop `tool_choice` when it names an unknown function.
    let mut tool_choice = prop(&clone, "tool_choice")?.cloned();
    let drop_tc = tool_choice
        .as_ref()
        .is_some_and(|tc| js_truthy(tc) && is_js_object(tc) && !tc.is_array())
        && tool_choice.as_ref().is_some_and(|tc| {
            let Value::Object(o) = tc else {
                return false;
            };
            if !strict_eq_str(o.get("type"), "function") {
                return false;
            }
            let name = o
                .get("name")
                .and_then(|v| v.as_str())
                .map(js_trim)
                .unwrap_or("");
            name.is_empty() || !valid_names.contains(name)
        });
    if drop_tc {
        tool_choice = None;
        if let Value::Object(o) = &mut clone {
            o.remove("tool_choice");
        }
    }
    Ok(Some(ToolNormalization {
        tools: prop(&clone, "tools")?.cloned().unwrap_or(Value::Null),
        tool_choice,
    }))
}

/// Find the first non-blank nested error message, scanning depth-first with a
/// depth cap of 6 (`codex.js:158-179`). `None` is JS `null`.
pub fn find_nested_message(value: &Value, depth: Option<f64>) -> Result<Option<String>, String> {
    find_nested_inner(value, depth.unwrap_or(0.0))
}

fn find_nested_inner(value: &Value, depth: f64) -> Result<Option<String>, String> {
    if !js_truthy(value) || depth > 6.0 || value.is_string() {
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
    let Value::Object(o) = value else {
        return Ok(None);
    };

    // The `message` / `error.message` / `response.error.message` fast paths
    // are checked in source order before the recursive `Object.values` walk.
    for candidate in nested_message_candidates(o)? {
        if !candidate.is_empty() {
            return Ok(Some(candidate));
        }
    }
    for child in object_values_js_order(o) {
        if let Some(found) = find_nested_inner(child, depth + 1.0)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn nested_message_candidates(o: &Map<String, Value>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    if let Some(m) = o.get("message").and_then(|v| v.as_str()) {
        out.push(js_trim(m).to_string());
    }
    if let Some(err) = o.get("error")
        && is_js_object(err)
        && !err.is_array()
        && let Value::Object(eo) = err
        && let Some(m) = eo.get("message").and_then(|v| v.as_str())
    {
        out.push(js_trim(m).to_string());
    }
    if let Some(resp) = o.get("response")
        && is_js_object(resp)
        && !resp.is_array()
        && let Value::Object(ro) = resp
        && let Some(err) = ro.get("error")
        && is_js_object(err)
        && !err.is_array()
        && let Value::Object(eo) = err
        && let Some(m) = eo.get("message").and_then(|v| v.as_str())
    {
        out.push(js_trim(m).to_string());
    }
    Ok(out)
}

/// Extract a Codex SSE error message (`codex.js:181-201`).
///
/// The typed signature takes `text: &str` and an arbitrary JS `fallback`
/// (`Value`), returning JS `null` when neither a message nor a truthy
/// fallback exists. A non-string `text` throws the recorded
/// `text?.match is not a function` TypeError; callers with arbitrary text
/// values can use [`extract_sse_error_message_value`].
pub fn extract_sse_error_message(
    text: &str,
    fallback: &Value,
) -> Result<Option<String>, String> {
    if let Some(m) = CAPACITY_PATTERN.find(text) {
        return Ok(Some(m.as_str().to_string()));
    }
    for piece in text.split('\n') {
        let line = piece.strip_suffix('\r').unwrap_or(piece);
        if !line.starts_with("data:") {
            continue;
        }
        let data = js_trim(&line[5..]);
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Value>(data)
            && let Some(msg) = find_nested_inner(&parsed, 0.0)?
        {
            return Ok(Some(msg));
        }
    }
    if js_truthy(fallback) {
        Ok(fallback.as_str().map(str::to_string))
    } else {
        Ok(Some(CODEX_MODEL_CAPACITY_MESSAGE.to_string()))
    }
}

/// `Value` boundary for [`extract_sse_error_message`]: applies JS
/// `String(text || "")` coercion, returning the recorded TypeError for a
/// non-string, non-nullish `text`.
pub fn extract_sse_error_message_value(
    text: &Value,
    fallback: &Value,
) -> Result<Option<String>, String> {
    let s = match text {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        _ => return Err("text?.match is not a function".into()),
    };
    extract_sse_error_message(&s, fallback)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
