//! JS bindings for `open-sse/translator/webTools.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `getRequestedToolNames`.
#[napi(js_name = "getRequestedToolNames")]
pub fn get_requested_tool_names(tools: String) -> napi::Result<String> {
    run(move || {
        let tools = crate::js::from_json(&tools)?;
        let out = port::get_requested_tool_names(tools)?;
        crate::js::to_json(&out)
    })
}

/// `resolveRequestedToolName`.
#[napi(js_name = "resolveRequestedToolName")]
pub fn resolve_requested_tool_name(
    emitted: String,
    requested_tools: String,
) -> napi::Result<String> {
    run(move || {
        let emitted = crate::js::from_json(&emitted)?;
        let requested_tools = crate::js::from_json(&requested_tools)?;
        let out = port::resolve_requested_tool_name(emitted, requested_tools)?;
        crate::js::to_json(&out)
    })
}

/// `parseLooseJsonObject`.
#[napi(js_name = "parseLooseJsonObject")]
pub fn parse_loose_json_object(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::parse_loose_json_object(raw)?;
        crate::js::to_json(&out)
    })
}

/// `stripRanges`.
#[napi(js_name = "stripRanges")]
pub fn strip_ranges(text: String, ranges: String) -> napi::Result<String> {
    run(move || {
        let text = crate::js::from_json(&text)?;
        let ranges = crate::js::from_json(&ranges)?;
        let out = port::strip_ranges(text, ranges)?;
        crate::js::to_json(&out)
    })
}

/// `toArgumentsString`.
#[napi(js_name = "toArgumentsString")]
pub fn to_arguments_string(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::to_arguments_string(value)?;
        crate::js::to_json(&out)
    })
}

/// `serializeToolsToPrompt`.
#[napi(js_name = "serializeToolsToPrompt")]
pub fn serialize_tools_to_prompt(tools: String, entropy: String) -> napi::Result<String> {
    run(move || {
        let tools = crate::js::from_json(&tools)?;
        let entropy = crate::js::from_json(&entropy)?;
        let out = port::serialize_tools_to_prompt(tools, entropy)?;
        crate::js::to_json(&out)
    })
}

/// `parseToolCallsFromText`.
#[napi(js_name = "parseToolCallsFromText")]
pub fn parse_tool_calls_from_text(
    text: String,
    id_seed: String,
    requested_tools: String,
    entropy: String,
) -> napi::Result<String> {
    run(move || {
        let text = crate::js::from_json(&text)?;
        let id_seed = crate::js::from_json(&id_seed)?;
        let requested_tools = crate::js::from_json(&requested_tools)?;
        let entropy = crate::js::from_json(&entropy)?;
        let out = port::parse_tool_calls_from_text(text, id_seed, requested_tools, entropy)?;
        crate::js::to_json(&out)
    })
}

/// `prepareToolMessages`.
#[napi(js_name = "prepareToolMessages")]
pub fn prepare_tool_messages(
    body_obj: String,
    messages: String,
    entropy: String,
) -> napi::Result<String> {
    run(move || {
        let body_obj = crate::js::from_json(&body_obj)?;
        let messages = crate::js::from_json(&messages)?;
        let entropy = crate::js::from_json(&entropy)?;
        let out = port::prepare_tool_messages(body_obj, messages, entropy)?;
        crate::js::to_json(&out)
    })
}

/// `buildToolAwareResult`.
#[napi(js_name = "buildToolAwareResult")]
pub fn build_tool_aware_result(
    raw_content: String,
    requested_tools: String,
    id_seed: String,
    entropy: String,
) -> napi::Result<String> {
    run(move || {
        let raw_content = crate::js::from_json(&raw_content)?;
        let requested_tools = crate::js::from_json(&requested_tools)?;
        let id_seed = crate::js::from_json(&id_seed)?;
        let entropy = crate::js::from_json(&entropy)?;
        let out = port::build_tool_aware_result(raw_content, requested_tools, id_seed, entropy)?;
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

static S_GET_REQUESTED_TOOL_NAMES_0: wire::Schema = wire::Schema::Dyn;
static S_GET_REQUESTED_TOOL_NAMES_OUT: wire::Schema = wire::Schema::Dyn;

/// `getRequestedToolNames` over the binary wire.
#[napi(js_name = "getRequestedToolNamesWire")]
pub fn get_requested_tool_names_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: Value = wire::read_value(r, &S_GET_REQUESTED_TOOL_NAMES_0)?;
        let out = &port::get_requested_tool_names(tools)?;
        wire::write_value(w, out, &S_GET_REQUESTED_TOOL_NAMES_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_REQUESTED_TOOL_NAME_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_REQUESTED_TOOL_NAME_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_REQUESTED_TOOL_NAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveRequestedToolName` over the binary wire.
#[napi(js_name = "resolveRequestedToolNameWire")]
pub fn resolve_requested_tool_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let emitted: Value = wire::read_value(r, &S_RESOLVE_REQUESTED_TOOL_NAME_0)?;
        let requested_tools: Value = wire::read_value(r, &S_RESOLVE_REQUESTED_TOOL_NAME_1)?;
        let out = &port::resolve_requested_tool_name(emitted, requested_tools)?;
        wire::write_value(w, out, &S_RESOLVE_REQUESTED_TOOL_NAME_OUT)?;
        Ok(())
    })
}

static S_PARSE_LOOSE_JSON_OBJECT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_LOOSE_JSON_OBJECT_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseLooseJsonObject` over the binary wire.
#[napi(js_name = "parseLooseJsonObjectWire")]
pub fn parse_loose_json_object_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: Value = wire::read_value(r, &S_PARSE_LOOSE_JSON_OBJECT_0)?;
        let out = &port::parse_loose_json_object(raw)?;
        wire::write_value(w, out, &S_PARSE_LOOSE_JSON_OBJECT_OUT)?;
        Ok(())
    })
}

static S_STRIP_RANGES_0: wire::Schema = wire::Schema::Dyn;
static S_STRIP_RANGES_1: wire::Schema = wire::Schema::Dyn;
static S_STRIP_RANGES_OUT: wire::Schema = wire::Schema::Dyn;

/// `stripRanges` over the binary wire.
#[napi(js_name = "stripRangesWire")]
pub fn strip_ranges_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = wire::read_value(r, &S_STRIP_RANGES_0)?;
        let ranges: Value = wire::read_value(r, &S_STRIP_RANGES_1)?;
        let out = &port::strip_ranges(text, ranges)?;
        wire::write_value(w, out, &S_STRIP_RANGES_OUT)?;
        Ok(())
    })
}

static S_TO_ARGUMENTS_STRING_0: wire::Schema = wire::Schema::Dyn;
static S_TO_ARGUMENTS_STRING_OUT: wire::Schema = wire::Schema::Dyn;

/// `toArgumentsString` over the binary wire.
#[napi(js_name = "toArgumentsStringWire")]
pub fn to_arguments_string_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: Value = wire::read_value(r, &S_TO_ARGUMENTS_STRING_0)?;
        let out = &port::to_arguments_string(value)?;
        wire::write_value(w, out, &S_TO_ARGUMENTS_STRING_OUT)?;
        Ok(())
    })
}
