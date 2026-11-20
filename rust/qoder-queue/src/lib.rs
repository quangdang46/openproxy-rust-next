//! JS bindings for `open-sse/shared/qoder/queue.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `parseQoderQueueInfo`.
#[napi(js_name = "parseQoderQueueInfo")]
pub fn parse_qoder_queue_info(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::parse_qoder_queue_info(input)?;
        crate::js::to_json(&out)
    })
}

/// `isQoderQueuedBody`.
#[napi(js_name = "isQoderQueuedBody")]
pub fn is_qoder_queued_body(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::is_qoder_queued_body(input)?;
        crate::js::to_json(&out)
    })
}

/// `computeQoderQueueDelayMs`.
#[napi(js_name = "computeQoderQueueDelayMs")]
pub fn compute_qoder_queue_delay_ms(info: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let info = crate::js::from_json(&info)?;
        let arg1 = crate::js::from_json(&arg1)?;
        let out = port::compute_qoder_queue_delay_ms(info, arg1)?;
        crate::js::to_json(&out)
    })
}

/// `parseQoderQueueStatus`.
#[napi(js_name = "parseQoderQueueStatus")]
pub fn parse_qoder_queue_status(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::parse_qoder_queue_status(input)?;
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

static S_PARSE_QODER_QUEUE_INFO_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_QODER_QUEUE_INFO_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseQoderQueueInfo` over the binary wire.
#[napi(js_name = "parseQoderQueueInfoWire")]
pub fn parse_qoder_queue_info_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_PARSE_QODER_QUEUE_INFO_0)?;
        let out = &port::parse_qoder_queue_info(input)?;
        wire::write_value(w, out, &S_PARSE_QODER_QUEUE_INFO_OUT)?;
        Ok(())
    })
}

static S_IS_QODER_QUEUED_BODY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_QODER_QUEUED_BODY_OUT: wire::Schema = wire::Schema::Dyn;

/// `isQoderQueuedBody` over the binary wire.
#[napi(js_name = "isQoderQueuedBodyWire")]
pub fn is_qoder_queued_body_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_IS_QODER_QUEUED_BODY_0)?;
        let out = &port::is_qoder_queued_body(input)?;
        wire::write_value(w, out, &S_IS_QODER_QUEUED_BODY_OUT)?;
        Ok(())
    })
}

static S_COMPUTE_QODER_QUEUE_DELAY_MS_0: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_QODER_QUEUE_DELAY_MS_OUT: wire::Schema = wire::Schema::Dyn;

/// `computeQoderQueueDelayMs` over the binary wire.
#[napi(js_name = "computeQoderQueueDelayMsWire")]
pub fn compute_qoder_queue_delay_ms_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let info: serde_json::Value = wire::read_value(r, &S_COMPUTE_QODER_QUEUE_DELAY_MS_0)?;
        let arg1: serde_json::Value = wire::read_dyn(r)?;
        let out = &port::compute_qoder_queue_delay_ms(info, arg1)?;
        wire::write_value(w, out, &S_COMPUTE_QODER_QUEUE_DELAY_MS_OUT)?;
        Ok(())
    })
}

static S_PARSE_QODER_QUEUE_STATUS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_QODER_QUEUE_STATUS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseQoderQueueStatus` over the binary wire.
#[napi(js_name = "parseQoderQueueStatusWire")]
pub fn parse_qoder_queue_status_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_PARSE_QODER_QUEUE_STATUS_0)?;
        let out = &port::parse_qoder_queue_status(input)?;
        wire::write_value(w, out, &S_PARSE_QODER_QUEUE_STATUS_OUT)?;
        Ok(())
    })
}
