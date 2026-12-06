//! JS bindings for `open-sse/handlers/chatCore.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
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

/// `stripContinuityFields`.
#[napi(js_name = "stripContinuityFields")]
pub fn strip_continuity_fields(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::strip_continuity_fields(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isTokenExpiringSoon`.
#[napi(js_name = "isTokenExpiringSoon")]
pub fn is_token_expiring_soon(expires_at: String, buffer_ms: String) -> napi::Result<String> {
    run(move || {
        let expires_at = js_bridge::js::from_json(&expires_at)?;
        let buffer_ms = js_bridge::js::from_json(&buffer_ms)?;
        let out = port::is_token_expiring_soon(expires_at, buffer_ms)?;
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

static S_STRIP_CONTINUITY_FIELDS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_CONTINUITY_FIELDS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stripContinuityFields` over the binary wire.
#[napi(js_name = "stripContinuityFieldsWire")]
pub fn strip_continuity_fields_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: Value = js_bridge::wire::read_value(r, &S_STRIP_CONTINUITY_FIELDS_0)?;
        let out = &port::strip_continuity_fields(body)?;
        js_bridge::wire::write_value(w, out, &S_STRIP_CONTINUITY_FIELDS_OUT)?;
        Ok(())
    })
}

static S_IS_TOKEN_EXPIRING_SOON_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_TOKEN_EXPIRING_SOON_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_TOKEN_EXPIRING_SOON_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isTokenExpiringSoon` over the binary wire.
#[napi(js_name = "isTokenExpiringSoonWire")]
pub fn is_token_expiring_soon_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let expires_at: Value = js_bridge::wire::read_value(r, &S_IS_TOKEN_EXPIRING_SOON_0)?;
        let buffer_ms: Value = js_bridge::wire::read_value(r, &S_IS_TOKEN_EXPIRING_SOON_1)?;
        let out = &port::is_token_expiring_soon(expires_at, buffer_ms)?;
        js_bridge::wire::write_value(w, out, &S_IS_TOKEN_EXPIRING_SOON_OUT)?;
        Ok(())
    })
}
