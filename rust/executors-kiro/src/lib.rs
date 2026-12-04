//! JS bindings for `rust/executors-kiro-oracle.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod utf16;
pub mod wire;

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

/// `concatChunks`.
#[napi(js_name = "concatChunks")]
pub fn concat_chunks(chunks: String, total_bytes: String) -> napi::Result<String> {
    run(move || {
        let chunks = crate::js::from_json(&chunks)?;
        let total_bytes = crate::js::from_json(&total_bytes)?;
        let out = port::concat_chunks(chunks, total_bytes)?;
        crate::js::to_json(&out)
    })
}

/// `appendRepairInstruction`.
#[napi(js_name = "appendRepairInstruction")]
pub fn append_repair_instruction(body: String, kind: String) -> napi::Result<String> {
    run(move || {
        let body = crate::js::from_json(&body)?;
        let kind = crate::js::from_json(&kind)?;
        let out = port::append_repair_instruction(body, kind)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeStopReason`.
#[napi(js_name = "normalizeStopReason")]
pub fn normalize_stop_reason(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::normalize_stop_reason(value)?;
        crate::js::to_json(&out)
    })
}

/// `stopDisposition`.
#[napi(js_name = "stopDisposition")]
pub fn stop_disposition(stop_reason: String, has_tool_calls: String) -> napi::Result<String> {
    run(move || {
        let stop_reason = crate::js::from_json(&stop_reason)?;
        let has_tool_calls = crate::js::from_json(&has_tool_calls)?;
        let out = port::stop_disposition(stop_reason, has_tool_calls)?;
        crate::js::to_json(&out)
    })
}

/// `mergeStopReason`.
#[napi(js_name = "mergeStopReason")]
pub fn merge_stop_reason(current: String, incoming: String) -> napi::Result<String> {
    run(move || {
        let current = crate::js::from_json(&current)?;
        let incoming = crate::js::from_json(&incoming)?;
        let out = port::merge_stop_reason(current, incoming)?;
        crate::js::to_json(&out)
    })
}

/// `isEllipsisOnly`.
#[napi(js_name = "isEllipsisOnly")]
pub fn is_ellipsis_only(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::is_ellipsis_only(value)?;
        crate::js::to_json(&out)
    })
}

/// `isShortFutureAction`.
#[napi(js_name = "isShortFutureAction")]
pub fn is_short_future_action(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::is_short_future_action(value)?;
        crate::js::to_json(&out)
    })
}

/// `encodeSSEError`.
#[napi(js_name = "encodeSSEError")]
pub fn encode_sse_error(code: String, message: String, details: String) -> napi::Result<String> {
    run(move || {
        let code = crate::js::from_json(&code)?;
        let message = crate::js::from_json(&message)?;
        let details = crate::js::from_json(&details)?;
        let out = port::encode_sse_error(code, message, details)?;
        crate::js::to_json(&out)
    })
}

/// `orderKiroBaseUrls`.
#[napi(js_name = "orderKiroBaseUrls")]
pub fn order_kiro_base_urls(base_urls: String, region: String) -> napi::Result<String> {
    run(move || {
        let base_urls = crate::js::from_json(&base_urls)?;
        let region = crate::js::from_json(&region)?;
        let out = port::order_kiro_base_urls(base_urls, region)?;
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

static S_CONCAT_CHUNKS_0: wire::Schema = wire::Schema::Dyn;
static S_CONCAT_CHUNKS_1: wire::Schema = wire::Schema::Dyn;
static S_CONCAT_CHUNKS_OUT: wire::Schema = wire::Schema::Dyn;

/// `concatChunks` over the binary wire.
#[napi(js_name = "concatChunksWire")]
pub fn concat_chunks_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let chunks: serde_json::Value = wire::read_value(r, &S_CONCAT_CHUNKS_0)?;
        let total_bytes: serde_json::Value = wire::read_value(r, &S_CONCAT_CHUNKS_1)?;
        let out = &port::concat_chunks(chunks, total_bytes)?;
        wire::write_value(w, out, &S_CONCAT_CHUNKS_OUT)?;
        Ok(())
    })
}

static S_APPEND_REPAIR_INSTRUCTION_0: wire::Schema = wire::Schema::Dyn;
static S_APPEND_REPAIR_INSTRUCTION_1: wire::Schema = wire::Schema::Dyn;
static S_APPEND_REPAIR_INSTRUCTION_OUT: wire::Schema = wire::Schema::Dyn;

/// `appendRepairInstruction` over the binary wire.
#[napi(js_name = "appendRepairInstructionWire")]
pub fn append_repair_instruction_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = wire::read_value(r, &S_APPEND_REPAIR_INSTRUCTION_0)?;
        let kind: serde_json::Value = wire::read_value(r, &S_APPEND_REPAIR_INSTRUCTION_1)?;
        let out = &port::append_repair_instruction(body, kind)?;
        wire::write_value(w, out, &S_APPEND_REPAIR_INSTRUCTION_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_STOP_REASON_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_STOP_REASON_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeStopReason` over the binary wire.
#[napi(js_name = "normalizeStopReasonWire")]
pub fn normalize_stop_reason_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_NORMALIZE_STOP_REASON_0)?;
        let out = &port::normalize_stop_reason(value)?;
        wire::write_value(w, out, &S_NORMALIZE_STOP_REASON_OUT)?;
        Ok(())
    })
}

static S_STOP_DISPOSITION_0: wire::Schema = wire::Schema::Dyn;
static S_STOP_DISPOSITION_1: wire::Schema = wire::Schema::Dyn;
static S_STOP_DISPOSITION_OUT: wire::Schema = wire::Schema::Dyn;

/// `stopDisposition` over the binary wire.
#[napi(js_name = "stopDispositionWire")]
pub fn stop_disposition_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stop_reason: serde_json::Value = wire::read_value(r, &S_STOP_DISPOSITION_0)?;
        let has_tool_calls: serde_json::Value = wire::read_value(r, &S_STOP_DISPOSITION_1)?;
        let out = &port::stop_disposition(stop_reason, has_tool_calls)?;
        wire::write_value(w, out, &S_STOP_DISPOSITION_OUT)?;
        Ok(())
    })
}

static S_MERGE_STOP_REASON_0: wire::Schema = wire::Schema::Dyn;
static S_MERGE_STOP_REASON_1: wire::Schema = wire::Schema::Dyn;
static S_MERGE_STOP_REASON_OUT: wire::Schema = wire::Schema::Dyn;

/// `mergeStopReason` over the binary wire.
#[napi(js_name = "mergeStopReasonWire")]
pub fn merge_stop_reason_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let current: serde_json::Value = wire::read_value(r, &S_MERGE_STOP_REASON_0)?;
        let incoming: serde_json::Value = wire::read_value(r, &S_MERGE_STOP_REASON_1)?;
        let out = &port::merge_stop_reason(current, incoming)?;
        wire::write_value(w, out, &S_MERGE_STOP_REASON_OUT)?;
        Ok(())
    })
}

static S_IS_ELLIPSIS_ONLY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ELLIPSIS_ONLY_OUT: wire::Schema = wire::Schema::Dyn;

/// `isEllipsisOnly` over the binary wire.
#[napi(js_name = "isEllipsisOnlyWire")]
pub fn is_ellipsis_only_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_ELLIPSIS_ONLY_0)?;
        let out = &port::is_ellipsis_only(value)?;
        wire::write_value(w, out, &S_IS_ELLIPSIS_ONLY_OUT)?;
        Ok(())
    })
}

static S_IS_SHORT_FUTURE_ACTION_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SHORT_FUTURE_ACTION_OUT: wire::Schema = wire::Schema::Dyn;

/// `isShortFutureAction` over the binary wire.
#[napi(js_name = "isShortFutureActionWire")]
pub fn is_short_future_action_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_IS_SHORT_FUTURE_ACTION_0)?;
        let out = &port::is_short_future_action(value)?;
        wire::write_value(w, out, &S_IS_SHORT_FUTURE_ACTION_OUT)?;
        Ok(())
    })
}

static S_ENCODE_SSE_ERROR_0: wire::Schema = wire::Schema::Dyn;
static S_ENCODE_SSE_ERROR_1: wire::Schema = wire::Schema::Dyn;
static S_ENCODE_SSE_ERROR_2: wire::Schema = wire::Schema::Dyn;
static S_ENCODE_SSE_ERROR_OUT: wire::Schema = wire::Schema::Dyn;

/// `encodeSSEError` over the binary wire.
#[napi(js_name = "encodeSSEErrorWire")]
pub fn encode_sse_error_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let code: serde_json::Value = wire::read_value(r, &S_ENCODE_SSE_ERROR_0)?;
        let message: serde_json::Value = wire::read_value(r, &S_ENCODE_SSE_ERROR_1)?;
        let details: serde_json::Value = wire::read_value(r, &S_ENCODE_SSE_ERROR_2)?;
        let out = &port::encode_sse_error(code, message, details)?;
        wire::write_value(w, out, &S_ENCODE_SSE_ERROR_OUT)?;
        Ok(())
    })
}

static S_ORDER_KIRO_BASE_URLS_0: wire::Schema = wire::Schema::Dyn;
static S_ORDER_KIRO_BASE_URLS_1: wire::Schema = wire::Schema::Dyn;
static S_ORDER_KIRO_BASE_URLS_OUT: wire::Schema = wire::Schema::Dyn;

/// `orderKiroBaseUrls` over the binary wire.
#[napi(js_name = "orderKiroBaseUrlsWire")]
pub fn order_kiro_base_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let base_urls: serde_json::Value = wire::read_value(r, &S_ORDER_KIRO_BASE_URLS_0)?;
        let region: serde_json::Value = wire::read_value(r, &S_ORDER_KIRO_BASE_URLS_1)?;
        let out = &port::order_kiro_base_urls(base_urls, region)?;
        wire::write_value(w, out, &S_ORDER_KIRO_BASE_URLS_OUT)?;
        Ok(())
    })
}
