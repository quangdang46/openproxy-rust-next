//! Tool normalization before dispatch — real-Rust port of 9router
//! `open-sse/utils/toolDeduper.js` (`dedupeTools`), migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior:
//! `js/9router/open-sse/utils/toolDeduper.js` (the JS wrapper replays the
//! returned `edits` onto `opts.messages`).
//!
//! Semantics, mirroring the recorded JS original:
//! - `tools` that is not a non-empty array is returned unchanged with an
//!   empty `stripped` list (the JS wrapper's early return produces the
//!   same shape).
//! - **Claude MCP dedup** (`opts.clientTool === "claude"` only): three rule
//!   sets — an MCP trigger tool (`mcp__exa__*`, `mcp__tavily__*`,
//!   `mcp__browsermcp__*`) strips the corresponding built-in tools
//!   (`WebSearch`, `WebFetch`, `mcp__workspace__web_fetch`,
//!   `mcp__Claude_in_Chrome__*`).
//! - **DeepSeek exact-name dedup** (`opts.model` resolves to a
//!   `deepseek-*` id after the `(level)` suffix strip and last `/`
//!   segment): first definition wins, later duplicates are dropped and
//!   reported in `stripped`.
//! - **`tool_reference` cleanup**: `tool_result` blocks in
//!   `opts.messages` whose `content` parts name a stripped tool are
//!   rewritten — kept parts preserved, or a single
//!   `[{type:"text", text:"[Tool X is unavailable]…"}]` note when nothing
//!   remains. The port cannot mutate the caller's messages, so the
//!   rewrites are returned as [`ContentEdit`]s; the JS wrapper (and Rust
//!   callers via [`apply_edits`]) replay them.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (233 cases) through
//! [`dedupe_tools`]; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`) are a rust-anything transport artifact;
//!   the typed API treats them as ordinary objects. Recorded cases
//!   containing markers are skipped and counted.
//! - **`opts: Option`.** JS `dedupeTools(tools)` defaults `opts` to `{}`
//!   for `undefined` and throws `TypeError` for `null`; `None` models
//!   `undefined`/absent. A `null` options object is unrepresentable —
//!   callers that need the throw keep the `napi-compat` bridge.
//! - **SameValueZero fallback.** For non-primitive tool names JS compares
//!   by reference identity; the typed API falls back to deep equality
//!   (names are strings in every real case — see `port.rs`).
//! - **`opts` non-object values** (string/number/bool/array) read as "no
//!   options" — matching JS property access yielding `undefined`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/utils/toolDeduper.js` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

// ---- JS-semantics helpers (plain JSON only) --------------------------------

/// JS truthiness for plain JSON values.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Named property read; only plain objects have members.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `String(v)` for the plain-JSON domain (template literals, `.test()`).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// JS strict equality `===` between a name value and a string literal.
fn strict_eq_str(name: &Value, s: &str) -> bool {
    matches!(name, Value::String(x) if x == s)
}

/// SameValueZero for Set membership on plain JSON. Non-primitives fall
/// back to deep equality — JS would use reference identity, but names
/// reaching here are strings in every real case.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(f64::NAN), y.as_f64().unwrap_or(f64::NAN));
            x == y || (x.is_nan() && y.is_nan())
        }
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Array(_), _) | (Value::Object(_), _) => a == b,
        _ => false,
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

// ---- dedup rules --------------------------------------------------------------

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

/// `matches(name, pattern)` — string patterns are `===`, regex `^lit`
/// prefixes test `String(name)`.
fn matches(name: &Value, pat: &Pat) -> bool {
    match pat {
        Pat::Exact(s) => strict_eq_str(name, s),
        Pat::Prefix(p) => js_to_string(name).starts_with(p),
    }
}

/// `t?.name || t?.function?.name || ""`
fn get_tool_name(t: &Value) -> Value {
    let name = prop(t, "name");
    if name.is_some_and(js_truthy) {
        return name.unwrap().clone();
    }
    let fname = prop(t, "function").and_then(|f| prop(f, "name"));
    if fname.is_some_and(js_truthy) {
        return fname.unwrap().clone();
    }
    Value::String(String::new())
}

static RE_DEEPSEEK_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^deepseek-").unwrap());
static RE_TRAILING_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^()]+\)\s*$").unwrap());

/// `isDeepSeekModel(modelId)` — non-strings and `""` are false; the id is
/// stripped of a trailing `(level)` suffix and reduced to its last `/`
/// segment before the `(?i)^deepseek-` test.
fn is_deepseek_model(model: Option<&Value>) -> bool {
    let Some(Value::String(s)) = model else {
        return false;
    };
    if s.is_empty() {
        return false;
    }
    let no_paren = RE_TRAILING_PAREN.replace(s, "");
    let trimmed = no_paren.trim();
    let base = match trimmed.rfind('/') {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    };
    RE_DEEPSEEK_PREFIX.is_match(base)
}

// ---- public API ----------------------------------------------------------------

/// The `opts` fields `dedupeTools` reads (`opts.clientTool`,
/// `opts.model`, `opts.messages`).
///
/// `from_value` performs the JS-faithful member reads: absent members and
/// `undefined` both model as `None`; `null` members model as
/// `Some(Value::Null)` (JS `null`), which the reads treat like `undefined`
/// for every field used here.
#[derive(Debug, Clone, Default)]
pub struct DedupeOptions {
    /// `opts.clientTool` — only the exact string `"claude"` enables the
    /// MCP-equivalent dedup rules.
    pub client_tool: Option<Value>,
    /// `opts.model` — model id, may carry a `(level)` thinking suffix.
    pub model: Option<Value>,
    /// `opts.messages` — translated messages; `tool_reference` blocks
    /// naming a stripped tool are rewritten via [`ContentEdit`]s.
    pub messages: Option<Value>,
}

impl DedupeOptions {
    /// Extract the options from a plain-JSON `opts` object. Non-object
    /// values yield all-`None` (JS property access returns `undefined`).
    pub fn from_value(opts: &Value) -> Self {
        Self {
            client_tool: prop(opts, "clientTool").cloned(),
            model: prop(opts, "model").cloned(),
            messages: prop(opts, "messages").cloned(),
        }
    }
}

/// One `tool_result.content` rewrite the caller must apply to
/// `opts.messages[msg].content[block]` — mirrors the `edits` entries the
/// JS adapter replays (N-API cannot mutate caller objects).
#[derive(Debug, Clone, PartialEq)]
pub struct ContentEdit {
    /// Index into the `messages` array.
    pub msg: usize,
    /// Index into the message's `content` array.
    pub block: usize,
    /// Replacement `content` value for that block.
    pub content: Value,
}

/// Result of [`dedupe_tools`]: the filtered `tools` array (or the
/// unchanged input for non-array input), the `stripped` tool names, and
/// the message edits to replay.
#[derive(Debug, Clone, PartialEq)]
pub struct DedupeOutcome {
    pub tools: Value,
    pub stripped: Vec<Value>,
    pub edits: Vec<ContentEdit>,
}

/// Replay [`ContentEdit`]s onto a `messages` value, mutating it in place —
/// the Rust equivalent of the JS wrapper's `block.content = e.content`
/// loop. Edits pointing outside the array shape are ignored, matching the
/// JS `if (block)` guard.
pub fn apply_edits(messages: &mut Value, edits: &[ContentEdit]) {
    let Some(msgs) = messages.as_array_mut() else {
        return;
    };
    for edit in edits {
        let Some(content) = msgs
            .get_mut(edit.msg)
            .and_then(|m| m.get_mut("content"))
            .and_then(Value::as_array_mut)
        else {
            continue;
        };
        if let Some(block) = content.get_mut(edit.block)
            && block.is_object()
        {
            block["content"] = edit.content.clone();
        }
    }
}

fn strict_eq_str_opt(v: Option<&Value>, s: &str) -> bool {
    v.is_some_and(|x| strict_eq_str(x, s))
}

/// Port of `cleanStrippedToolReferences` — returns the edits the caller
/// replays via [`apply_edits`].
fn clean_stripped_tool_references(
    messages: Option<&Value>,
    stripped_names: &[Value],
) -> Vec<ContentEdit> {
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
            edits.push(ContentEdit {
                msg: mi,
                block: bi,
                content: new_content,
            });
        }
    }
    edits
}

/// Port of `dedupeTools` (`open-sse/utils/toolDeduper.js`) — the typed
/// domain version returning `{ tools, stripped, edits }` in one struct.
///
/// `opts` is `None` for the JS `opts = {}` default (`undefined`/absent).
pub fn dedupe_tools(tools: &Value, opts: Option<&DedupeOptions>) -> DedupeOutcome {
    let empty = DedupeOptions::default();
    let opts = opts.unwrap_or(&empty);
    if !matches!(tools, Value::Array(a) if !a.is_empty()) {
        return DedupeOutcome {
            tools: tools.clone(),
            stripped: Vec::new(),
            edits: Vec::new(),
        };
    }
    let tool_items = tools.as_array().unwrap();

    let is_claude = opts
        .client_tool
        .as_ref()
        .is_some_and(|v| strict_eq_str(v, "claude"));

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

    if is_deepseek_model(opts.model.as_ref()) {
        let mut seen: Vec<Value> = Vec::new();
        for (i, t) in tool_items.iter().enumerate() {
            let n = get_tool_name(t);
            if !js_truthy(&n) {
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
        return DedupeOutcome {
            tools: tools.clone(),
            stripped: Vec::new(),
            edits: Vec::new(),
        };
    }

    let edits = clean_stripped_tool_references(opts.messages.as_ref(), &to_strip);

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

    DedupeOutcome {
        tools: Value::Array(out_tools),
        stripped: stripped_items,
        edits,
    }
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
