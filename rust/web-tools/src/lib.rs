//! Typed API for `open-sse/translator/webTools.js` — tool-call translation
//! helpers for web-cookie providers (DeepSeek Web, Perplexity Web,
//! ChatGPT Web, Gemini Web).
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default build).
//! - `port` is the pure-Rust port engine the typed API delegates to. It is
//!   kept compiled unconditionally: it has no napi dependencies, it is the
//!   implementation the recorded corpus was verified against, and
//!   `deepseekwebtools-rs` consumes `webtools_rs::port` for its own port.
//!   Full de-scaffolding (re-implementing the JS-semantics helpers inside
//!   the typed surface) is tracked as follow-up work — see
//!   `docs/migration/real-crate-migration.md` §3 Tier 3.
//! - `js`/`utf16` are thin re-exports of the permanent `js-bridge` crate.
//! - `wire` + `napi_api` (the `#[napi]` exports and binary wire) exist only
//!   under the non-default `napi-compat` feature — the transition bridge
//!   for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! `serde_json::Value` remains in signatures where the domain genuinely is
//! arbitrary JSON (tool specs, message arrays, request bodies — plan §2.2/§7).
//! Scalar results are decoded to Rust strings/structs; lone-surrogate JS
//! strings (`{"$utf16":[…]}` wire markers) decode lossy via
//! `String::from_utf16_lossy` — documented `INTENTIONAL_CHANGE` divergence,
//! identical in kind to the other converted crates.
//!
//! `getToolNonce` is NOT ported (WeakMap keyed on object identity +
//! `Math.random()` cannot cross any bridge). Callers pass the nonce
//! through [`Entropy`]; `now` feeds `buildToolAwareResult`'s
//! `${idSeed}-${Date.now()}` seed and falls back to the OS clock when
//! absent, matching `Date.now()`.

use js_bridge::js::{number as js_number, string_units, undefined as js_undefined};
use serde_json::{Map, Value, json};

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi_api;

// ---------------------------------------------------------------------------
// Decode helpers (wire-marker aware)
// ---------------------------------------------------------------------------

/// Decode a JS string value (plain `Value::String` or a `{"$utf16":[…]}`
/// marker) to a Rust `String`, lossy on lone surrogates. Non-strings yield
/// `""` — callers only invoke this on fields the port produced as strings.
fn js_string(v: &Value) -> String {
    string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Entropy — the `{"nonce": <string>, "now": <epoch ms>}` side channel that
// replaces `getToolNonce(tools)` / `Date.now()` in the JS original.
// ---------------------------------------------------------------------------

/// Side-channel values the JS `getToolNonce`/`Date.now()` calls provided.
///
/// - `nonce`: the per-`tools[]` secret binding injected into `<tool>` blocks.
///   `None` models JS `undefined`/absent — the prompt builders then emit an
///   empty nonce and `parseToolCallsFromText` accepts any `_nonce`.
/// - `now`: epoch milliseconds for `buildToolAwareResult`'s id seed;
///   `None` falls back to the OS clock (`Date.now()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entropy {
    pub nonce: Option<String>,
    pub now: Option<f64>,
}

impl Entropy {
    pub fn new(nonce: Option<String>, now: Option<f64>) -> Self {
        Self { nonce, now }
    }

    /// Wire shape consumed by `port`: `{"nonce": …, "now": …}` with only the
    /// set fields present; `None` when both are absent (models `undefined`).
    pub fn to_value(&self) -> Option<Value> {
        let mut m = Map::new();
        if let Some(n) = &self.nonce {
            m.insert("nonce".into(), Value::String(n.clone()));
        }
        if let Some(n) = self.now {
            m.insert("now".into(), js_number(n));
        }
        if m.is_empty() {
            None
        } else {
            Some(Value::Object(m))
        }
    }
}

// ---------------------------------------------------------------------------
// getRequestedToolNames / resolveRequestedToolName
// ---------------------------------------------------------------------------

/// One entry of `getRequestedToolNames`' result: the tool name as emitted
/// and its normalized (lowercase, `[a-z0-9]`-only) form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestedToolName {
    pub original: String,
    pub normalized: String,
}

impl RequestedToolName {
    /// Wire shape `{original, normalized}` consumed by
    /// [`resolve_requested_tool_name`].
    pub fn to_value(&self) -> Value {
        json!({ "original": self.original, "normalized": self.normalized })
    }
}

/// `getRequestedToolNames(tools)` — deduplicated `{original, normalized}`
/// pairs from `tools[].function.name` (trimmed, non-empty). Non-array input
/// yields an empty list, exactly like the JS original.
pub fn get_requested_tool_names(tools: &Value) -> Vec<RequestedToolName> {
    let out = port::get_requested_tool_names(tools.clone()).unwrap_or(Value::Null);
    out.as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let o = item.as_object()?;
                    Some(RequestedToolName {
                        original: js_string(o.get("original")?),
                        normalized: js_string(o.get("normalized")?),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `resolveRequestedToolName(emitted, requestedTools)` — fuzzy-match an
/// emitted tool name against the requested list. Returns the winning
/// `original` name, or `None` when nothing scores above the JS thresholds
/// (0.72 absolute, 0.98 with a 0.08 margin over the runner-up).
///
/// `requested_tools` stays `Value`: the JS original iterates ANY iterable
/// (`for…of`) and reads `.original`/`.normalized` off each item, so strings,
/// Sets and sparse arrays all have defined (mostly `null`-result)
/// behavior. The canonical producer is [`get_requested_tool_names`]; feed
/// its output back as `Value::Array(names.iter().map(RequestedToolName::to_value))`.
/// An empty iterable returns `Some(emitted)` verbatim, matching
/// `requestedTools.length === 0 → return emitted`.
pub fn resolve_requested_tool_name(
    emitted: &str,
    requested_tools: &Value,
) -> Result<Option<String>, String> {
    let out = port::resolve_requested_tool_name(
        Value::String(emitted.to_string()),
        requested_tools.clone(),
    )?;
    Ok(if out.is_null() {
        None
    } else {
        Some(js_string(&out))
    })
}

// ---------------------------------------------------------------------------
// parseLooseJsonObject / stripRanges / toArgumentsString
// ---------------------------------------------------------------------------

/// `parseLooseJsonObject(raw)` — strips code fences, tries the raw and
/// normalized forms through `JSON.parse`, and returns the parsed value only
/// when it is a non-null object. `Ok(None)` models the JS `null` result.
pub fn parse_loose_json_object(raw: &str) -> Result<Option<Value>, String> {
    match port::parse_loose_json_object(Value::String(raw.to_string()))? {
        Value::Null => Ok(None),
        v => Ok(Some(v)),
    }
}

/// One `{start, end}` exclusion range for [`strip_ranges`] — UTF-16 unit
/// offsets into `text`, exactly the shape `findTagBlocks` produces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StripRange {
    pub start: f64,
    pub end: f64,
}

/// `stripRanges(text, ranges)` — removes accepted `<tool>`/`<tool_call>`
/// blocks (whole-line aware), collapses 3+ newlines to 2, and trims.
/// Ranges are re-sorted descending internally, as in the JS original.
/// Non-finite `start`/`end` values are supported via the `$num` wire
/// markers (`js_number`), matching JS `NaN`/`Infinity` semantics.
pub fn strip_ranges(text: &str, ranges: &[StripRange]) -> Result<String, String> {
    let items: Vec<Value> = ranges
        .iter()
        .map(|r| json!({ "start": js_number(r.start), "end": js_number(r.end) }))
        .collect();
    let out = port::strip_ranges(Value::String(text.to_string()), Value::Array(items))?;
    Ok(js_string(&out))
}

/// `toArgumentsString(value)` — normalize a tool-call `arguments` payload
/// to a JSON string: strings that parse as objects are re-stringified
/// (canonical form), other strings pass through verbatim, non-strings are
/// `JSON.stringify`ed (`{}` on failure), `undefined` → `"{}"`.
pub fn to_arguments_string(value: &Value) -> Result<String, String> {
    Ok(js_string(&port::to_arguments_string(value.clone())?))
}

// ---------------------------------------------------------------------------
// serializeToolsToPrompt
// ---------------------------------------------------------------------------

/// `serializeToolsToPrompt(tools)` — renders the client-tool `<tool>`
/// protocol preamble plus one `- name: description\n  parameters: …` line
/// per tool. Returns `""` when `tools` is not a non-empty array or the
/// nonce is empty.
pub fn serialize_tools_to_prompt(
    tools: &Value,
    entropy: Option<&Entropy>,
) -> Result<String, String> {
    let out = port::serialize_tools_to_prompt(
        tools.clone(),
        entropy.and_then(|e| e.to_value()),
    )?;
    Ok(js_string(&out))
}

// ---------------------------------------------------------------------------
// parseToolCallsFromText
// ---------------------------------------------------------------------------

/// An OpenAI-style tool call emitted by [`parse_tool_calls_from_text`]:
/// `{id, type: "function", function: {name, arguments}}` where
/// `arguments` is the JSON-string form produced by [`to_arguments_string`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: String,
}

/// `{id, type, function}` — `kind` is the JS `type` field (`"function"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    pub id: String,
    pub kind: String,
    pub function: ToolCallFunction,
}

impl ToolCall {
    /// Rebuild the wire shape `{id, type, function: {name, arguments}}`.
    pub fn to_value(&self) -> Value {
        json!({
            "id": self.id,
            "type": self.kind,
            "function": { "name": self.function.name, "arguments": self.function.arguments },
        })
    }
}

fn decode_tool_call(v: &Value) -> Option<ToolCall> {
    let o = v.as_object()?;
    let f = o.get("function")?.as_object()?;
    Some(ToolCall {
        id: js_string(o.get("id")?),
        kind: js_string(o.get("type")?),
        function: ToolCallFunction {
            name: js_string(f.get("name")?),
            arguments: js_string(f.get("arguments")?),
        },
    })
}

fn decode_tool_calls(v: Option<&Value>) -> Option<Vec<ToolCall>> {
    match v {
        Some(Value::Array(items)) => Some(items.iter().filter_map(decode_tool_call).collect()),
        _ => None,
    }
}

/// Result of [`parse_tool_calls_from_text`]: `content` is the reply text
/// with accepted tool blocks stripped; `tool_calls` is `None` where the JS
/// original returns `toolCalls: null`.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedToolCalls {
    pub content: String,
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// `parseToolCallsFromText(text, idSeed = "call", requestedTools)`.
///
/// - `text`: the model reply. Non-string JS inputs are unrepresentable in
///   the typed API (documented divergence — real callers pass strings).
/// - `id_seed`: `None` models JS `undefined` → `"call"`.
/// - `requested_tools`: the request's `tools` array (arbitrary JSON).
/// - `entropy`: the nonce side channel; a present-but-wrong `_nonce` in a
///   `<tool>` block makes it count as plain text, as in JS.
pub fn parse_tool_calls_from_text(
    text: &str,
    id_seed: Option<&str>,
    requested_tools: &Value,
    entropy: Option<&Entropy>,
) -> Result<ParsedToolCalls, String> {
    let id_seed_v = id_seed.map_or_else(js_undefined, |s| Value::String(s.to_string()));
    let out = port::parse_tool_calls_from_text(
        Value::String(text.to_string()),
        id_seed_v,
        requested_tools.clone(),
        entropy.and_then(|e| e.to_value()),
    )?;
    let o = out.as_object().cloned().unwrap_or_default();
    Ok(ParsedToolCalls {
        content: js_string(o.get("content").unwrap_or(&Value::Null)),
        tool_calls: decode_tool_calls(o.get("toolCalls")),
    })
}

// ---------------------------------------------------------------------------
// prepareToolMessages
// ---------------------------------------------------------------------------

/// Result of [`prepare_tool_messages`]. `requested_tools` and
/// `effective_messages` stay `Value`: they echo or extend arbitrary
/// request-body JSON (message objects with provider-specific fields).
#[derive(Clone, Debug)]
pub struct PreparedToolMessages {
    pub has_tools: bool,
    pub requested_tools: Value,
    pub effective_messages: Value,
}

/// `prepareToolMessages(bodyObj, messages)` — when `bodyObj.tools` is a
/// non-empty array, appends the client-tool system prompt as a final
/// `system` message and folds a protocol reminder into the last `user`
/// message's content (string or text-part array).
pub fn prepare_tool_messages(
    body_obj: &Value,
    messages: &Value,
    entropy: Option<&Entropy>,
) -> Result<PreparedToolMessages, String> {
    let out = port::prepare_tool_messages(
        body_obj.clone(),
        messages.clone(),
        entropy.and_then(|e| e.to_value()),
    )?;
    let o = out.as_object().cloned().unwrap_or_default();
    Ok(PreparedToolMessages {
        has_tools: matches!(o.get("hasTools"), Some(Value::Bool(true))),
        requested_tools: o
            .get("requestedTools")
            .cloned()
            .unwrap_or_else(js_undefined),
        effective_messages: o
            .get("effectiveMessages")
            .cloned()
            .unwrap_or_else(js_undefined),
    })
}

// ---------------------------------------------------------------------------
// buildToolAwareResult
// ---------------------------------------------------------------------------

/// `finishReason` of [`ToolAwareResult`]: `"tool_calls"` when at least one
/// tool call was parsed, `"stop"` otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolFinishReason {
    Stop,
    ToolCalls,
}

impl ToolFinishReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::ToolCalls => "tool_calls",
        }
    }
}

/// Result of [`build_tool_aware_result`]: the stripped reply `content`
/// (arbitrary JSON echo when the input was not a plain string), the parsed
/// `tool_calls` (`None` = JS `null`), and the finish reason.
#[derive(Clone, Debug)]
pub struct ToolAwareResult {
    pub content: Value,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub finish_reason: ToolFinishReason,
}

/// `buildToolAwareResult(rawContent, requestedTools, idSeed = "call")` —
/// runs [`parse_tool_calls_from_text`] with an id seed of
/// `{idSeed}-{now}` and folds the outcome into a finish-reason result.
///
/// `raw_content` stays `Value` because the JS original passes non-string
/// content through verbatim into `content`.
pub fn build_tool_aware_result(
    raw_content: &Value,
    requested_tools: &Value,
    id_seed: Option<&str>,
    entropy: Option<&Entropy>,
) -> Result<ToolAwareResult, String> {
    let id_seed_v = id_seed.map_or_else(js_undefined, |s| Value::String(s.to_string()));
    let out = port::build_tool_aware_result(
        raw_content.clone(),
        requested_tools.clone(),
        id_seed_v,
        entropy.and_then(|e| e.to_value()),
    )?;
    let o = out.as_object().cloned().unwrap_or_default();
    let finish_reason = match js_string(o.get("finishReason").unwrap_or(&Value::Null)).as_str() {
        "tool_calls" => ToolFinishReason::ToolCalls,
        _ => ToolFinishReason::Stop,
    };
    Ok(ToolAwareResult {
        content: o.get("content").cloned().unwrap_or_else(js_undefined),
        tool_calls: decode_tool_calls(o.get("toolCalls")),
        finish_reason,
    })
}
