//! Typed API for `js/9router/open-sse/translator/deepseekWebTools.js` —
//! DeepSeek Web tool-call prompt serialization, conversation-prompt
//! building, and staged tool-call parsing.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default build).
//! - `port` is the pure-Rust port engine (no napi deps) the typed API
//!   delegates to; it consumes `webtools_rs::port` for the shared
//!   `<tool>`-block machinery. Kept compiled unconditionally — see
//!   `docs/migration/real-crate-migration.md` §3 Tier 3.
//! - `js`/`utf16` are thin re-exports of the permanent `js-bridge` crate.
//! - `wire` + `napi_bridge` (the `#[napi]` exports and binary wire) exist
//!   only under the non-default `napi-compat` feature — the transition
//!   bridge for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! The staged parse result keeps `content`/`tool_calls`/`recognized` as
//! `serde_json::Value`: they are verbatim passthroughs of either the model
//! text or the JS-side `parseFullWidthDsmlCalls` result (Ajv-bound, stays
//! JS per PORT-NOTES.md). String fields decode lossy from `$utf16` wire
//! markers (`String::from_utf16_lossy`) — documented divergence.

use js_bridge::js::{is_undefined, string_units, undefined as js_undefined};
use serde_json::Value;
use webtools_rs::Entropy;

pub mod port;
// ---------------------------------------------------------------------------
// Typed API
// ---------------------------------------------------------------------------

/// Decode a JS string-ish value (plain string or `$utf16` marker) to a Rust
/// `String`, lossy on lone surrogates.
fn js_string(v: &Value) -> String {
    string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

fn opt_string(v: Option<&Value>) -> Option<String> {
    v.filter(|v| !v.is_null() && !is_undefined(v))
        .map(js_string)
}

/// `serializeDeepSeekToolPrompt(tools, nonce)` — renders the DeepSeek Web
/// `<tool>` protocol prompt (schema spread + `_nonce` binding + required
/// dedup). Returns `""` for empty/non-array `tools` or an empty nonce.
///
/// `tools` stays `Value` (arbitrary tool-spec JSON); the nonce comes through
/// [`Entropy::nonce`] — `None` models the JS `undefined`/empty-nonce path.
pub fn serialize_deep_seek_tool_prompt(
    tools: &Value,
    entropy: Option<&Entropy>,
) -> Result<String, String> {
    let out = port::serialize_deep_seek_tool_prompt(
        tools.clone(),
        entropy.and_then(|e| e.to_value()).unwrap_or_else(js_undefined),
    )?;
    Ok(js_string(&out))
}

/// `buildToolConversationPrompt(messages, toolSystemPrompt)` — folds chat
/// messages plus the serialized tool system prompt into the single prompt
/// string DeepSeek Web expects (roles `system`/`user`/`assistant`/`tool`,
/// image-markdown stripping, tool-call name resolution).
///
/// Both parameters stay `Value`: message arrays carry provider-specific
/// fields (`tool_call_id`, `name`, content parts) that pass through.
pub fn build_tool_conversation_prompt(
    messages: &Value,
    tool_system_prompt: &Value,
) -> Result<String, String> {
    let out = port::build_tool_conversation_prompt(messages.clone(), tool_system_prompt.clone())?;
    Ok(js_string(&out))
}

/// Which stage of the staged pipeline produced the result — mirrors the
/// `oracle.mjs` contract consumed by the JS adapter
/// (`deepseekWebToolBinding.js` applies the real finalize/bind step).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeepSeekStage {
    /// No tool calls claimed — `content` passthrough, `tool_calls` null.
    None,
    /// Calls parsed but not Ajv-bound — JS runs `finalizeParsedToolCalls`.
    Parsed,
    /// Fully bound — JS runs `finalizeBoundCalls`.
    Bound,
}

impl DeepSeekStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Parsed => "parsed",
            Self::Bound => "bound",
        }
    }
}

/// Staged result of [`parse_deep_seek_tool_calls`].
///
/// - `raw_text`: the normalized reply text; absent (`None`) for
///   [`DeepSeekStage::None`], matching the oracle contract (no `rawText`
///   key on stage `"none"`).
/// - `content` / `tool_calls`: verbatim Values (`tool_calls` is `null` or
///   an array of provider-shaped call objects — kept `Value` because the
///   binding layer, not this crate, owns their final shape).
/// - `recognized`: passthrough of the DSML/native-recognition flag when the
///   JS original emits it.
#[derive(Clone, Debug)]
pub struct DeepSeekToolParse {
    pub stage: DeepSeekStage,
    pub raw_text: Option<String>,
    pub content: Value,
    pub tool_calls: Value,
    pub recognized: Option<Value>,
}

/// `parseDeepSeekToolCalls(text, idSeed = "call", requestedTools, entropy,
/// forkDsml)` — staged DeepSeek tool-call parser.
///
/// - `text`: model reply (`&str`; non-string JS input is unrepresentable —
///   documented divergence).
/// - `id_seed`: `None` models JS `undefined` → `"call"`.
/// - `requested_tools`: the request's `tools` array (arbitrary JSON).
/// - `entropy`: nonce side channel ([`Entropy::nonce`]); `None` → empty.
/// - `fork_dsml`: the verbatim JS-side `parseFullWidthDsmlCalls` result —
///   `{content, toolCalls, recognized}` or any other value the JS original
///   tolerates (`$undefined`/`null`/non-object all read as "not recognized").
///   `None` models JS `undefined`.
pub fn parse_deep_seek_tool_calls(
    text: &str,
    id_seed: Option<&str>,
    requested_tools: &Value,
    entropy: Option<&Entropy>,
    fork_dsml: Option<&Value>,
) -> Result<DeepSeekToolParse, String> {
    let id_seed_v = id_seed.map_or_else(js_undefined, |s| Value::String(s.to_string()));
    let fork_v = fork_dsml.cloned().unwrap_or_else(js_undefined);
    let ent_v = entropy.and_then(|e| e.to_value()).unwrap_or_else(js_undefined);
    let out = port::parse_deep_seek_tool_calls(
        Value::String(text.to_string()),
        id_seed_v,
        requested_tools.clone(),
        ent_v,
        fork_v,
    )?;
    let o = out.as_object().cloned().unwrap_or_default();
    let stage = match o.get("stage").and_then(Value::as_str) {
        Some("parsed") => DeepSeekStage::Parsed,
        Some("bound") => DeepSeekStage::Bound,
        _ => DeepSeekStage::None,
    };
    Ok(DeepSeekToolParse {
        stage,
        raw_text: opt_string(o.get("rawText")),
        content: o.get("content").cloned().unwrap_or_else(js_undefined),
        tool_calls: o.get("toolCalls").cloned().unwrap_or(Value::Null),
        recognized: o
            .get("recognized")
            .filter(|r| !is_undefined(r) && !r.is_null())
            .cloned(),
    })
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------
//
// Everything below is the rust-anything JS↔Rust scaffold kept ONLY so
// `index.cjs` keeps working during the transition (GOAL.md directive 4).
// The typed API above is the supported surface. Sunset: delete this module,
// src/{js,utf16,wire,port}.rs, index.cjs once the JS wrapper is retired.

#[cfg(feature = "napi-compat")]
mod napi_bridge {
    use napi_derive::napi;
    use serde_json::Value;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `serializeDeepSeekToolPrompt`.
#[napi(js_name = "serializeDeepSeekToolPrompt")]
pub fn serialize_deep_seek_tool_prompt(tools: String, nonce: String) -> napi::Result<String> {
    run(move || {
        let tools = js_bridge::js::from_json(&tools)?;
        let nonce = js_bridge::js::from_json(&nonce)?;
        let out = crate::port::serialize_deep_seek_tool_prompt(tools, nonce)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildToolConversationPrompt`.
#[napi(js_name = "buildToolConversationPrompt")]
pub fn build_tool_conversation_prompt(
    messages: String,
    tool_system_prompt: String,
) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let tool_system_prompt = js_bridge::js::from_json(&tool_system_prompt)?;
        let out = crate::port::build_tool_conversation_prompt(messages, tool_system_prompt)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseDeepSeekToolCalls`.
#[napi(js_name = "parseDeepSeekToolCalls")]
pub fn parse_deep_seek_tool_calls(
    text: String,
    id_seed: String,
    requested_tools: String,
    entropy: String,
    fork_dsml: String,
) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let id_seed = js_bridge::js::from_json(&id_seed)?;
        let requested_tools = js_bridge::js::from_json(&requested_tools)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let fork_dsml = js_bridge::js::from_json(&fork_dsml)?;
        let out =
            crate::port::parse_deep_seek_tool_calls(text, id_seed, requested_tools, entropy, fork_dsml)?;
        js_bridge::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut js_bridge::wire::Reader, &mut js_bridge::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = js_bridge::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut js_bridge::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: js_bridge::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(js_bridge::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = js_bridge::wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `serializeDeepSeekToolPrompt` over the binary wire.
#[napi(js_name = "serializeDeepSeekToolPromptWire")]
pub fn serialize_deep_seek_tool_prompt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: Value = js_bridge::wire::read_value(r, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_0)?;
        let nonce: Value = js_bridge::wire::read_value(r, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_1)?;
        let out = &crate::port::serialize_deep_seek_tool_prompt(tools, nonce)?;
        js_bridge::wire::write_value(w, out, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_OUT)?;
        Ok(())
    })
}

static S_BUILD_TOOL_CONVERSATION_PROMPT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_TOOL_CONVERSATION_PROMPT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_TOOL_CONVERSATION_PROMPT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildToolConversationPrompt` over the binary wire.
#[napi(js_name = "buildToolConversationPromptWire")]
pub fn build_tool_conversation_prompt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: Value = js_bridge::wire::read_value(r, &S_BUILD_TOOL_CONVERSATION_PROMPT_0)?;
        let tool_system_prompt: Value = js_bridge::wire::read_value(r, &S_BUILD_TOOL_CONVERSATION_PROMPT_1)?;
        let out = &crate::port::build_tool_conversation_prompt(messages, tool_system_prompt)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_TOOL_CONVERSATION_PROMPT_OUT)?;
        Ok(())
    })
}

static S_PARSE_DEEP_SEEK_TOOL_CALLS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_3: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_4: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseDeepSeekToolCalls` over the binary wire.
#[napi(js_name = "parseDeepSeekToolCallsWire")]
pub fn parse_deep_seek_tool_calls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = js_bridge::wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_0)?;
        let id_seed: Value = js_bridge::wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_1)?;
        let requested_tools: Value = js_bridge::wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_2)?;
        let entropy: Value = js_bridge::wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_3)?;
        let fork_dsml: Value = js_bridge::wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_4)?;
        let out =
            &crate::port::parse_deep_seek_tool_calls(text, id_seed, requested_tools, entropy, fork_dsml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_DEEP_SEEK_TOOL_CALLS_OUT)?;
        Ok(())
    })
}
}
