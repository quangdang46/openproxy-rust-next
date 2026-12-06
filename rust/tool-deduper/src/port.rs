//! The Rust port of `open-sse/utils/toolDeduper.js`.
//!
//! `dedupeTools(tools, opts)` — tool normalization before dispatch:
//! MCP-equivalent built-in dedup (Claude clients), exact-name dedup for
//! DeepSeek models, and `tool_reference` cleanup inside `tool_result`
//! content. The message mutation cannot cross N-API, so the port also
//! returns `edits` (`{msg, block, content}`) which the JS adapter replays
//! onto `opts.messages` — same pattern as `codexToolSchema`.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

// CLAUDE_BLOCK constants used by the source (translator/schema/blocks.js).
const BLOCK_TEXT: &str = "text";
const BLOCK_TOOL_RESULT: &str = "tool_result";
const BLOCK_TOOL_REFERENCE: &str = "tool_reference";

// DEDUP_RULES: string patterns are exact `===`, regex patterns are `^lit`
// prefixes with no flags — equivalent to `starts_with` on the ToString'd name.
#[derive(Clone, Copy)]
enum Pat {
    Exact(&'static str),
    Prefix(&'static str),
}

struct Rule {
    triggers: &'static [Pat],
    strip: &'static [Pat],
}

static RULE_EXA_STRIP: &[Pat] = &[
    Pat::Exact("WebSearch"),
    Pat::Exact("WebFetch"),
    Pat::Exact("mcp__workspace__web_fetch"),
];
static RULE_TAVILY_STRIP: &[Pat] = &[
    Pat::Exact("WebSearch"),
    Pat::Exact("WebFetch"),
    Pat::Exact("mcp__workspace__web_fetch"),
];
static RULE_BROWSER_STRIP: &[Pat] = &[Pat::Prefix("mcp__Claude_in_Chrome__")];

static DEDUP_RULES: &[Rule] = &[
    Rule {
        triggers: &[
            Pat::Exact("mcp__exa__web_search_exa"),
            Pat::Exact("mcp__exa__web_fetch_exa"),
        ],
        strip: RULE_EXA_STRIP,
    },
    Rule {
        triggers: &[
            Pat::Exact("mcp__tavily__tavily_search"),
            Pat::Exact("mcp__tavily__tavily_extract"),
        ],
        strip: RULE_TAVILY_STRIP,
    },
    Rule {
        triggers: &[Pat::Prefix("mcp__browsermcp__")],
        strip: RULE_BROWSER_STRIP,
    },
];

// ---- JS-semantics helpers ----

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get(key))
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) if !is_undef(v) => o.get(key),
        _ => None,
    }
}

/// JS truthiness for wire values.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(_) => {
            if is_undef(v) {
                return false;
            }
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return !units.is_empty();
            }
            true
        }
    }
}

/// `String(v)` for template literals and regex `.test()` coercion.
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(f)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if let Some(b) = marker(v, "$bytes").and_then(|b| b.as_array()) {
                b.iter()
                    .filter_map(|n| n.as_u64())
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            } else if marker(v, "$map").is_some() {
                "[object Map]".to_string()
            } else if marker(v, "$set").is_some() {
                "[object Set]".to_string()
            } else if marker(v, "$date").is_some() {
                "[object Date]".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS strict equality `===` between a name value and a string literal.
fn strict_eq_str(name: &Value, s: &str) -> bool {
    match name {
        Value::String(x) => x == s,
        Value::Object(_) => {
            js_bridge::js::string_units(name).is_some_and(|u| String::from_utf16_lossy(&u) == s)
        }
        _ => false,
    }
}

/// `matches(name, pattern)` — string patterns are `===`, regex `^lit`
/// prefixes test `String(name)`.
fn matches(name: &Value, pat: &Pat) -> bool {
    match pat {
        Pat::Exact(s) => strict_eq_str(name, s),
        Pat::Prefix(p) => js_to_string(name).starts_with(p),
    }
}

/// SameValueZero for Set membership (`seen`, `toStrip`, `toDrop` names).
/// Objects fall back to deep equality — JS would use reference identity,
/// but names reaching here are strings in every real case.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    if is_undef(a) || is_undef(b) {
        return is_undef(a) && is_undef(b);
    }
    // normalize numeric/string markers to primitives first
    let na = js_bridge::js::as_number(a);
    let nb = js_bridge::js::as_number(b);
    if na.is_some() || nb.is_some() {
        return match (na, nb) {
            (Some(x), Some(y)) => x == y || (x.is_nan() && y.is_nan()),
            _ => false,
        };
    }
    let ua = js_bridge::js::string_units(a);
    let ub = js_bridge::js::string_units(b);
    if ua.is_some() || ub.is_some() {
        return match (ua, ub) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        };
    }
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::String(x), Value::String(y)) => x == y,
        _ => a == b,
    }
}

fn set_has(set: &[Value], v: &Value) -> bool {
    set.iter().any(|x| same_value_zero(x, v))
}

fn set_add(set: &mut Vec<Value>, v: Value) {
    if !set_has(set, &v) {
        set.push(v);
    }
}

/// `t?.name || t?.function?.name || ""`
fn get_tool_name(t: &Value) -> Value {
    let name = prop(t, "name").cloned();
    if name.as_ref().is_some_and(truthy) {
        return name.unwrap();
    }
    let fname = prop(t, "function").and_then(|f| prop(f, "name")).cloned();
    if fname.as_ref().is_some_and(truthy) {
        return fname.unwrap();
    }
    Value::String(String::new())
}

static RE_DEEPSEEK_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^deepseek-").unwrap());
static RE_TRAILING_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^()]+\)\s*$").unwrap());

/// `isDeepSeekModel(modelId)` — same predicate as the provider-models port
/// (`rust/provider-models`): non-strings and "" are false; the id is stripped
/// of a trailing `(level)` suffix and reduced to its last `/` segment before
/// the `(?i)^deepseek-` test. Inlined because linking `models-rs` leaks its
/// napi exports (incl. `rustAnythingWireInit`) into this cdylib.
fn is_deepseek_model(model: &Value) -> bool {
    let s = match model {
        Value::String(s) => s.clone(),
        Value::Object(_) => match js_bridge::js::string_units(model) {
            Some(u) => String::from_utf16_lossy(&u),
            None => return false,
        },
        _ => return false,
    };
    if s.is_empty() {
        return false;
    }
    let no_paren = RE_TRAILING_PAREN.replace(&s, "");
    let trimmed = no_paren.trim();
    let base = match trimmed.rfind('/') {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    };
    RE_DEEPSEEK_PREFIX.is_match(base)
}

/// Port of `cleanStrippedToolReferences` — returns the edits the JS adapter
/// replays: `{ msg, block, content }` per mutated `tool_result` block.
fn clean_stripped_tool_references(
    messages: Option<&Value>,
    stripped_names: &[Value],
) -> Vec<Value> {
    let mut edits = Vec::new();
    if stripped_names.is_empty() {
        return edits;
    }
    let Some(Value::Array(msgs)) = messages else {
        return edits;
    };
    for (mi, msg) in msgs.iter().enumerate() {
        let Some(Value::Array(content)) = prop(msg, "content") else {
            continue;
        };
        for (bi, block) in content.iter().enumerate() {
            // block?.type !== "tool_result" || !Array.isArray(block.content)
            if !strict_eq_str_opt(prop(block, "type"), BLOCK_TOOL_RESULT) {
                continue;
            }
            let Some(Value::Array(parts)) = prop(block, "content") else {
                continue;
            };
            // removed = parts that are tool_reference naming a stripped tool
            let removed_idx: Vec<usize> = parts
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    strict_eq_str_opt(prop(p, "type"), BLOCK_TOOL_REFERENCE)
                        && prop(p, "tool_name").is_some_and(|n| set_has(stripped_names, n))
                })
                .map(|(i, _)| i)
                .collect();
            if removed_idx.is_empty() {
                continue;
            }
            let kept: Vec<Value> = parts
                .iter()
                .enumerate()
                .filter(|(i, _)| !removed_idx.contains(i))
                .map(|(_, p)| p.clone())
                .collect();
            let new_content = if !kept.is_empty() {
                Value::Array(kept)
            } else {
                // [{ type: "text", text: "[Tool X is unavailable]\n..." }]
                let text = removed_idx
                    .iter()
                    .map(|&i| {
                        format!(
                            "[Tool {} is unavailable]",
                            js_to_string(prop(&parts[i], "tool_name").unwrap_or(&Value::Null))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut note = Map::new();
                note.insert("type".to_string(), Value::String(BLOCK_TEXT.to_string()));
                note.insert("text".to_string(), Value::String(text));
                Value::Array(vec![Value::Object(note)])
            };
            edits.push(serde_json::json!({
                "msg": mi,
                "block": bi,
                "content": new_content,
            }));
        }
    }
    edits
}

fn strict_eq_str_opt(v: Option<&Value>, s: &str) -> bool {
    v.is_some_and(|x| strict_eq_str(x, s))
}

/// Shared core: returns `(tools, stripped, edits)`.
fn dedupe(tools: &Value, opts_in: &Value) -> Result<(Value, Value, Vec<Value>), String> {
    // `opts = {}` default applies to undefined; null throws on property access.
    let opts_owned;
    let opts = if is_undef(opts_in) {
        opts_owned = Value::Object(Map::new());
        &opts_owned
    } else {
        opts_in
    };
    if !matches!(tools, Value::Array(a) if !a.is_empty()) {
        return Ok((tools.clone(), Value::Array(vec![]), Vec::new()));
    }
    let tool_items = tools.as_array().unwrap();

    // opts = {} default already applied by caller for undefined;
    // null throws on `opts.clientTool` access.
    if matches!(opts, Value::Null) {
        return Err("TypeError: Cannot read properties of null (reading 'clientTool')".to_string());
    }
    let client_tool = prop(opts, "clientTool");
    let is_claude = client_tool.is_some_and(|v| strict_eq_str(v, "claude"));

    let names: Vec<Value> = tool_items.iter().map(get_tool_name).collect();
    let mut to_strip: Vec<Value> = Vec::new();
    let mut to_drop: Vec<usize> = Vec::new();

    if is_claude {
        for rule in DEDUP_RULES {
            let has_trigger = names
                .iter()
                .any(|n| rule.triggers.iter().any(|p| matches(n, p)));
            if !has_trigger {
                continue;
            }
            for n in &names {
                if rule.strip.iter().any(|p| matches(n, p)) {
                    set_add(&mut to_strip, n.clone());
                }
            }
        }
    }

    let model = prop(opts, "model")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    if is_deepseek_model(&model) {
        let mut seen: Vec<Value> = Vec::new();
        for (i, t) in tool_items.iter().enumerate() {
            let n = get_tool_name(t);
            if !truthy(&n) {
                continue;
            }
            if set_has(&seen, &n) {
                if !to_drop.contains(&i) {
                    to_drop.push(i);
                }
            } else {
                set_add(&mut seen, n);
            }
        }
    }

    if to_strip.is_empty() && to_drop.is_empty() {
        return Ok((tools.clone(), Value::Array(vec![]), Vec::new()));
    }

    let edits = clean_stripped_tool_references(prop(opts, "messages"), &to_strip);

    let out_tools: Vec<Value> = tool_items
        .iter()
        .enumerate()
        .filter(|(i, t)| !to_drop.contains(i) && !set_has(&to_strip, &get_tool_name(t)))
        .map(|(_, t)| t.clone())
        .collect();

    let mut stripped_items: Vec<Value> = to_drop
        .iter()
        .map(|&i| get_tool_name(&tool_items[i]))
        .collect();
    stripped_items.extend(to_strip.iter().cloned());

    Ok((Value::Array(out_tools), Value::Array(stripped_items), edits))
}

/// Port of `dedupeTools` (`open-sse/utils/toolDeduper.js:80`) — parity shape
/// `{ tools, stripped }` (edits dropped; the JS adapter uses the `*Edits`
/// export and replays them).
pub fn dedupe_tools(tools: Value, opts: Value) -> Result<Value, String> {
    let (tools, stripped, _) = dedupe(&tools, &opts)?;
    let mut out = Map::new();
    out.insert("tools".to_string(), tools);
    out.insert("stripped".to_string(), stripped);
    Ok(Value::Object(out))
}

/// Adapter export: `{ tools, stripped, edits }` — `edits` lists the
/// `tool_result.content` replacements the JS side must apply to
/// `opts.messages` (N-API cannot mutate caller objects).
pub fn dedupe_tools_edits(tools: Value, opts: Value) -> Result<Value, String> {
    let (tools, stripped, edits) = dedupe(&tools, &opts)?;
    let mut out = Map::new();
    out.insert("tools".to_string(), tools);
    out.insert("stripped".to_string(), stripped);
    out.insert("edits".to_string(), Value::Array(edits));
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_mcp_dedup() {
        let tools = serde_json::json!([
            {"name":"WebSearch","function":{"name":"ws"}},
            {"name":"mcp__exa__web_search_exa"},
            {"name":"mcp__tavily__tavily_search"}
        ]);
        let opts = serde_json::json!({"clientTool":"claude","messages":[]});
        let out = dedupe_tools(tools, opts).unwrap();
        let names: Vec<&str> = out["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap_or(""))
            .collect();
        assert_eq!(
            names,
            ["mcp__exa__web_search_exa", "mcp__tavily__tavily_search"]
        );
    }

    #[test]
    fn deepseek_dup_names() {
        let tools = serde_json::json!([
            {"name":"a"},{"name":"b"},{"name":"a"},{"name":"a"}
        ]);
        let opts = serde_json::json!({"model":"deepseek-v4-pro"});
        let out = dedupe_tools(tools, opts).unwrap();
        assert_eq!(out["tools"].as_array().unwrap().len(), 2);
        assert_eq!(out["stripped"], serde_json::json!(["a", "a"]));
    }

    #[test]
    fn non_array_passthrough() {
        let out = dedupe_tools(Value::Null, js_bridge::js::undefined()).unwrap();
        assert!(out["tools"].is_null());
        assert_eq!(out["stripped"], serde_json::json!([]));
    }
}
