//! JS bindings for `open-sse/utils/streamHelpers.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

use crate::port;
use js_bridge::wire;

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

/// `parseSSELine`.
#[napi(js_name = "parseSSELine")]
pub fn parse_sse_line(line: String, format: String) -> napi::Result<String> {
    run(move || {
        let line = js_bridge::js::from_json(&line)?;
        let format = js_bridge::js::from_json(&format)?;
        let out = port::parse_sse_line(line, Some(format))?;
        js_bridge::js::to_json(&out)
    })
}

/// `hasValuableContent`.
#[napi(js_name = "hasValuableContent")]
pub fn has_valuable_content(chunk: String, format: String) -> napi::Result<String> {
    run(move || {
        let chunk = js_bridge::js::from_json(&chunk)?;
        let format = js_bridge::js::from_json(&format)?;
        let out = port::has_valuable_content(chunk, format)?;
        js_bridge::js::to_json(&out)
    })
}

/// `ensureStreamToolCallIds`.
#[napi(js_name = "ensureStreamToolCallIds")]
pub fn ensure_stream_tool_call_ids(chunk: String, seen_ids: String) -> napi::Result<String> {
    run(move || {
        let chunk = js_bridge::js::from_json(&chunk)?;
        let seen_ids = js_bridge::js::from_json(&seen_ids)?;
        let out = port::ensure_stream_tool_call_ids(chunk, seen_ids)?;
        js_bridge::js::to_json(&out)
    })
}

/// `fixInvalidId`.
#[napi(js_name = "fixInvalidId")]
pub fn fix_invalid_id(parsed: String) -> napi::Result<String> {
    run(move || {
        let parsed = js_bridge::js::from_json(&parsed)?;
        let out = port::fix_invalid_id(parsed)?;
        js_bridge::js::to_json(&out)
    })
}

/// `ensureStreamToolCallIdsEdits` — adapter export returning
/// `{ changed, tc_ids, seen }`; the JS wrapper replays the edits onto the
/// original `chunk`/`seenIds` (N-API cannot mutate JS objects/Maps).
#[napi(js_name = "ensureStreamToolCallIdsEdits")]
pub fn ensure_stream_tool_call_ids_edits(chunk: String, seen_ids: String) -> napi::Result<String> {
    run(move || {
        let chunk = js_bridge::js::from_json(&chunk)?;
        let seen_ids = js_bridge::js::from_json(&seen_ids)?;
        let out = port::ensure_stream_tool_call_ids_edits(chunk, seen_ids)?;
        js_bridge::js::to_json(&out)
    })
}

/// `fixInvalidIdEdits` — adapter export returning `{ changed, id }`; the JS
/// wrapper assigns `parsed.id` when `changed`.
#[napi(js_name = "fixInvalidIdEdits")]
pub fn fix_invalid_id_edits(parsed: String) -> napi::Result<String> {
    run(move || {
        let parsed = js_bridge::js::from_json(&parsed)?;
        let out = port::fix_invalid_id_edits(parsed)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatSSE`.
#[napi(js_name = "formatSSE")]
pub fn format_sse(data: String, source_format: String) -> napi::Result<String> {
    run(move || {
        let data = js_bridge::js::from_json(&data)?;
        let source_format = js_bridge::js::from_json(&source_format)?;
        let out = port::format_sse(data, source_format)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildStreamErrorBytes`.
#[napi(js_name = "buildStreamErrorBytes")]
pub fn build_stream_error_bytes(
    status_code: String,
    message: String,
    client_format: String,
) -> napi::Result<String> {
    run(move || {
        let status_code = js_bridge::js::from_json(&status_code)?;
        let message = js_bridge::js::from_json(&message)?;
        let client_format = js_bridge::js::from_json(&client_format)?;
        let out = port::build_stream_error_bytes(status_code, message, client_format)?;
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

static S_PARSE_SSE_LINE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_SSE_LINE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseSSELine` over the binary wire.
#[napi(js_name = "parseSSELineWire")]
pub fn parse_sse_line_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let line: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_SSE_LINE_0)?;
        let format: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::parse_sse_line(line, format)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_SSE_LINE_OUT)?;
        Ok(())
    })
}

static S_HAS_VALUABLE_CONTENT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_HAS_VALUABLE_CONTENT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_HAS_VALUABLE_CONTENT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `hasValuableContent` over the binary wire.
#[napi(js_name = "hasValuableContentWire")]
pub fn has_valuable_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let chunk: serde_json::Value = js_bridge::wire::read_value(r, &S_HAS_VALUABLE_CONTENT_0)?;
        let format: serde_json::Value = js_bridge::wire::read_value(r, &S_HAS_VALUABLE_CONTENT_1)?;
        let out = &port::has_valuable_content(chunk, format)?;
        js_bridge::wire::write_value(w, out, &S_HAS_VALUABLE_CONTENT_OUT)?;
        Ok(())
    })
}

static S_ENSURE_STREAM_TOOL_CALL_IDS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENSURE_STREAM_TOOL_CALL_IDS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENSURE_STREAM_TOOL_CALL_IDS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `ensureStreamToolCallIds` over the binary wire.
#[napi(js_name = "ensureStreamToolCallIdsWire")]
pub fn ensure_stream_tool_call_ids_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let chunk: serde_json::Value = js_bridge::wire::read_value(r, &S_ENSURE_STREAM_TOOL_CALL_IDS_0)?;
        let seen_ids: serde_json::Value = js_bridge::wire::read_value(r, &S_ENSURE_STREAM_TOOL_CALL_IDS_1)?;
        let out = &port::ensure_stream_tool_call_ids(chunk, seen_ids)?;
        js_bridge::wire::write_value(w, out, &S_ENSURE_STREAM_TOOL_CALL_IDS_OUT)?;
        Ok(())
    })
}

static S_FIX_INVALID_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FIX_INVALID_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `fixInvalidId` over the binary wire.
#[napi(js_name = "fixInvalidIdWire")]
pub fn fix_invalid_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let parsed: serde_json::Value = js_bridge::wire::read_value(r, &S_FIX_INVALID_ID_0)?;
        let out = &port::fix_invalid_id(parsed)?;
        js_bridge::wire::write_value(w, out, &S_FIX_INVALID_ID_OUT)?;
        Ok(())
    })
}

static S_FORMAT_SSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_SSE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_SSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatSSE` over the binary wire.
#[napi(js_name = "formatSSEWire")]
pub fn format_sse_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_SSE_0)?;
        let source_format: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_SSE_1)?;
        let out = &port::format_sse(data, source_format)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_SSE_OUT)?;
        Ok(())
    })
}

static S_BUILD_STREAM_ERROR_BYTES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_STREAM_ERROR_BYTES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_STREAM_ERROR_BYTES_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_STREAM_ERROR_BYTES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildStreamErrorBytes` over the binary wire.
#[napi(js_name = "buildStreamErrorBytesWire")]
pub fn build_stream_error_bytes_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let status_code: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_STREAM_ERROR_BYTES_0)?;
        let message: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_STREAM_ERROR_BYTES_1)?;
        let client_format: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_STREAM_ERROR_BYTES_2)?;
        let out = &port::build_stream_error_bytes(status_code, message, client_format)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_STREAM_ERROR_BYTES_OUT)?;
        Ok(())
    })
}
