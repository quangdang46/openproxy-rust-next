//! JS bindings for `js/9router/open-sse/translator/deepseekWebTools.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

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
        let tools = crate::js::from_json(&tools)?;
        let nonce = crate::js::from_json(&nonce)?;
        let out = port::serialize_deep_seek_tool_prompt(tools, nonce)?;
        crate::js::to_json(&out)
    })
}

/// `buildToolConversationPrompt`.
#[napi(js_name = "buildToolConversationPrompt")]
pub fn build_tool_conversation_prompt(
    messages: String,
    tool_system_prompt: String,
) -> napi::Result<String> {
    run(move || {
        let messages = crate::js::from_json(&messages)?;
        let tool_system_prompt = crate::js::from_json(&tool_system_prompt)?;
        let out = port::build_tool_conversation_prompt(messages, tool_system_prompt)?;
        crate::js::to_json(&out)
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
        let text = crate::js::from_json(&text)?;
        let id_seed = crate::js::from_json(&id_seed)?;
        let requested_tools = crate::js::from_json(&requested_tools)?;
        let entropy = crate::js::from_json(&entropy)?;
        let fork_dsml = crate::js::from_json(&fork_dsml)?;
        let out =
            port::parse_deep_seek_tool_calls(text, id_seed, requested_tools, entropy, fork_dsml)?;
        crate::js::to_json(&out)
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
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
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

static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_0: wire::Schema = wire::Schema::Dyn;
static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_1: wire::Schema = wire::Schema::Dyn;
static S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_OUT: wire::Schema = wire::Schema::Dyn;

/// `serializeDeepSeekToolPrompt` over the binary wire.
#[napi(js_name = "serializeDeepSeekToolPromptWire")]
pub fn serialize_deep_seek_tool_prompt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: Value = wire::read_value(r, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_0)?;
        let nonce: Value = wire::read_value(r, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_1)?;
        let out = &port::serialize_deep_seek_tool_prompt(tools, nonce)?;
        wire::write_value(w, out, &S_SERIALIZE_DEEP_SEEK_TOOL_PROMPT_OUT)?;
        Ok(())
    })
}

static S_BUILD_TOOL_CONVERSATION_PROMPT_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_TOOL_CONVERSATION_PROMPT_1: wire::Schema = wire::Schema::Dyn;
static S_BUILD_TOOL_CONVERSATION_PROMPT_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildToolConversationPrompt` over the binary wire.
#[napi(js_name = "buildToolConversationPromptWire")]
pub fn build_tool_conversation_prompt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: Value = wire::read_value(r, &S_BUILD_TOOL_CONVERSATION_PROMPT_0)?;
        let tool_system_prompt: Value = wire::read_value(r, &S_BUILD_TOOL_CONVERSATION_PROMPT_1)?;
        let out = &port::build_tool_conversation_prompt(messages, tool_system_prompt)?;
        wire::write_value(w, out, &S_BUILD_TOOL_CONVERSATION_PROMPT_OUT)?;
        Ok(())
    })
}

static S_PARSE_DEEP_SEEK_TOOL_CALLS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_1: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_2: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_3: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_4: wire::Schema = wire::Schema::Dyn;
static S_PARSE_DEEP_SEEK_TOOL_CALLS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseDeepSeekToolCalls` over the binary wire.
#[napi(js_name = "parseDeepSeekToolCallsWire")]
pub fn parse_deep_seek_tool_calls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_0)?;
        let id_seed: Value = wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_1)?;
        let requested_tools: Value = wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_2)?;
        let entropy: Value = wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_3)?;
        let fork_dsml: Value = wire::read_value(r, &S_PARSE_DEEP_SEEK_TOOL_CALLS_4)?;
        let out =
            &port::parse_deep_seek_tool_calls(text, id_seed, requested_tools, entropy, fork_dsml)?;
        wire::write_value(w, out, &S_PARSE_DEEP_SEEK_TOOL_CALLS_OUT)?;
        Ok(())
    })
}
