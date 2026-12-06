//! napi exports — gated behind the `napi` feature so the crate can also
//! be used as a pure rlib dependency (e.g. by deepseekwebtools-rs) without
//! leaking duplicate #[napi] registrations into the consumer cdylib.

use napi_derive::napi;

#[allow(unused_imports)]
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

/// `getRequestedToolNames`.
#[napi(js_name = "getRequestedToolNames")]
pub fn get_requested_tool_names(tools: String) -> napi::Result<String> {
    run(move || {
        let tools = js_bridge::js::from_json(&tools)?;
        let out = crate::port::get_requested_tool_names(tools)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveRequestedToolName`.
#[napi(js_name = "resolveRequestedToolName")]
pub fn resolve_requested_tool_name(
    emitted: String,
    requested_tools: String,
) -> napi::Result<String> {
    run(move || {
        let emitted = js_bridge::js::from_json(&emitted)?;
        let requested_tools = js_bridge::js::from_json(&requested_tools)?;
        let out = crate::port::resolve_requested_tool_name(emitted, requested_tools)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseLooseJsonObject`.
#[napi(js_name = "parseLooseJsonObject")]
pub fn parse_loose_json_object(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = js_bridge::js::from_json(&raw)?;
        let out = crate::port::parse_loose_json_object(raw)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stripRanges`.
#[napi(js_name = "stripRanges")]
pub fn strip_ranges(text: String, ranges: String) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let ranges = js_bridge::js::from_json(&ranges)?;
        let out = crate::port::strip_ranges(text, ranges)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toArgumentsString`.
#[napi(js_name = "toArgumentsString")]
pub fn to_arguments_string(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = crate::port::to_arguments_string(value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `serializeToolsToPrompt`.
#[napi(js_name = "serializeToolsToPrompt")]
pub fn serialize_tools_to_prompt(tools: String, entropy: String) -> napi::Result<String> {
    run(move || {
        let tools = js_bridge::js::from_json(&tools)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = crate::port::serialize_tools_to_prompt(tools, entropy)?;
        js_bridge::js::to_json(&out)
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
        let text = js_bridge::js::from_json(&text)?;
        let id_seed = js_bridge::js::from_json(&id_seed)?;
        let requested_tools = js_bridge::js::from_json(&requested_tools)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = crate::port::parse_tool_calls_from_text(text, id_seed, requested_tools, entropy)?;
        js_bridge::js::to_json(&out)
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
        let body_obj = js_bridge::js::from_json(&body_obj)?;
        let messages = js_bridge::js::from_json(&messages)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = crate::port::prepare_tool_messages(body_obj, messages, entropy)?;
        js_bridge::js::to_json(&out)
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
        let raw_content = js_bridge::js::from_json(&raw_content)?;
        let requested_tools = js_bridge::js::from_json(&requested_tools)?;
        let id_seed = js_bridge::js::from_json(&id_seed)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = crate::port::build_tool_aware_result(raw_content, requested_tools, id_seed, entropy)?;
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

static S_GET_REQUESTED_TOOL_NAMES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_REQUESTED_TOOL_NAMES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getRequestedToolNames` over the binary wire.
#[napi(js_name = "getRequestedToolNamesWire")]
pub fn get_requested_tool_names_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: Value = js_bridge::wire::read_value(r, &S_GET_REQUESTED_TOOL_NAMES_0)?;
        let out = &crate::port::get_requested_tool_names(tools)?;
        js_bridge::wire::write_value(w, out, &S_GET_REQUESTED_TOOL_NAMES_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_REQUESTED_TOOL_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_REQUESTED_TOOL_NAME_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_REQUESTED_TOOL_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveRequestedToolName` over the binary wire.
#[napi(js_name = "resolveRequestedToolNameWire")]
pub fn resolve_requested_tool_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let emitted: Value = js_bridge::wire::read_value(r, &S_RESOLVE_REQUESTED_TOOL_NAME_0)?;
        let requested_tools: Value = js_bridge::wire::read_value(r, &S_RESOLVE_REQUESTED_TOOL_NAME_1)?;
        let out = &crate::port::resolve_requested_tool_name(emitted, requested_tools)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_REQUESTED_TOOL_NAME_OUT)?;
        Ok(())
    })
}

static S_PARSE_LOOSE_JSON_OBJECT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_LOOSE_JSON_OBJECT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseLooseJsonObject` over the binary wire.
#[napi(js_name = "parseLooseJsonObjectWire")]
pub fn parse_loose_json_object_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: Value = js_bridge::wire::read_value(r, &S_PARSE_LOOSE_JSON_OBJECT_0)?;
        let out = &crate::port::parse_loose_json_object(raw)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_LOOSE_JSON_OBJECT_OUT)?;
        Ok(())
    })
}

static S_STRIP_RANGES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_RANGES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_RANGES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stripRanges` over the binary wire.
#[napi(js_name = "stripRangesWire")]
pub fn strip_ranges_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = js_bridge::wire::read_value(r, &S_STRIP_RANGES_0)?;
        let ranges: Value = js_bridge::wire::read_value(r, &S_STRIP_RANGES_1)?;
        let out = &crate::port::strip_ranges(text, ranges)?;
        js_bridge::wire::write_value(w, out, &S_STRIP_RANGES_OUT)?;
        Ok(())
    })
}

static S_TO_ARGUMENTS_STRING_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_ARGUMENTS_STRING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toArgumentsString` over the binary wire.
#[napi(js_name = "toArgumentsStringWire")]
pub fn to_arguments_string_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: Value = js_bridge::wire::read_value(r, &S_TO_ARGUMENTS_STRING_0)?;
        let out = &crate::port::to_arguments_string(value)?;
        js_bridge::wire::write_value(w, out, &S_TO_ARGUMENTS_STRING_OUT)?;
        Ok(())
    })
}
