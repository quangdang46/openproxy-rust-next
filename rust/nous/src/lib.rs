//! JS bindings for `open-sse/services/nous.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `normalizeNousModels`.
#[napi(js_name = "normalizeNousModels")]
pub fn normalize_nous_models(payload: String) -> napi::Result<String> {
    run(move || {
        let payload = crate::js::from_json(&payload)?;
        let out = port::normalize_nous_models(payload)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeNousFreeModels`.
#[napi(js_name = "normalizeNousFreeModels")]
pub fn normalize_nous_free_models(payload: String) -> napi::Result<String> {
    run(move || {
        let payload = crate::js::from_json(&payload)?;
        let out = port::normalize_nous_free_models(payload)?;
        crate::js::to_json(&out)
    })
}

/// `createNousApiKeyProbe`.
#[napi(js_name = "createNousApiKeyProbe")]
pub fn create_nous_api_key_probe(api_key: String) -> napi::Result<String> {
    run(move || {
        let api_key = crate::js::from_json(&api_key)?;
        let out = port::create_nous_api_key_probe(api_key)?;
        crate::js::to_json(&out)
    })
}

/// `isNousApiKeyAccepted`.
#[napi(js_name = "isNousApiKeyAccepted")]
pub fn is_nous_api_key_accepted(status: String) -> napi::Result<String> {
    run(move || {
        let status = crate::js::from_json(&status)?;
        let out = port::is_nous_api_key_accepted(status)?;
        crate::js::to_json(&out)
    })
}

/// `getNousApiKeyValidationError`.
#[napi(js_name = "getNousApiKeyValidationError")]
pub fn get_nous_api_key_validation_error(status: String) -> napi::Result<String> {
    run(move || {
        let status = crate::js::from_json(&status)?;
        let out = port::get_nous_api_key_validation_error(status)?;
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

static S_NORMALIZE_NOUS_MODELS_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_NOUS_MODELS_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeNousModels` over the binary wire.
#[napi(js_name = "normalizeNousModelsWire")]
pub fn normalize_nous_models_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let payload: serde_json::Value = wire::read_value(r, &S_NORMALIZE_NOUS_MODELS_0)?;
        let out = &port::normalize_nous_models(payload)?;
        wire::write_value(w, out, &S_NORMALIZE_NOUS_MODELS_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_NOUS_FREE_MODELS_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_NOUS_FREE_MODELS_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeNousFreeModels` over the binary wire.
#[napi(js_name = "normalizeNousFreeModelsWire")]
pub fn normalize_nous_free_models_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let payload: serde_json::Value = wire::read_value(r, &S_NORMALIZE_NOUS_FREE_MODELS_0)?;
        let out = &port::normalize_nous_free_models(payload)?;
        wire::write_value(w, out, &S_NORMALIZE_NOUS_FREE_MODELS_OUT)?;
        Ok(())
    })
}

static S_CREATE_NOUS_API_KEY_PROBE_0: wire::Schema = wire::Schema::Dyn;
static S_CREATE_NOUS_API_KEY_PROBE_OUT: wire::Schema = wire::Schema::Dyn;

/// `createNousApiKeyProbe` over the binary wire.
#[napi(js_name = "createNousApiKeyProbeWire")]
pub fn create_nous_api_key_probe_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let api_key: serde_json::Value = wire::read_value(r, &S_CREATE_NOUS_API_KEY_PROBE_0)?;
        let out = &port::create_nous_api_key_probe(api_key)?;
        wire::write_value(w, out, &S_CREATE_NOUS_API_KEY_PROBE_OUT)?;
        Ok(())
    })
}

static S_IS_NOUS_API_KEY_ACCEPTED_0: wire::Schema = wire::Schema::Dyn;
static S_IS_NOUS_API_KEY_ACCEPTED_OUT: wire::Schema = wire::Schema::Dyn;

/// `isNousApiKeyAccepted` over the binary wire.
#[napi(js_name = "isNousApiKeyAcceptedWire")]
pub fn is_nous_api_key_accepted_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let status: serde_json::Value = wire::read_value(r, &S_IS_NOUS_API_KEY_ACCEPTED_0)?;
        let out = &port::is_nous_api_key_accepted(status)?;
        wire::write_value(w, out, &S_IS_NOUS_API_KEY_ACCEPTED_OUT)?;
        Ok(())
    })
}

static S_GET_NOUS_API_KEY_VALIDATION_ERROR_0: wire::Schema = wire::Schema::Dyn;
static S_GET_NOUS_API_KEY_VALIDATION_ERROR_OUT: wire::Schema = wire::Schema::Dyn;

/// `getNousApiKeyValidationError` over the binary wire.
#[napi(js_name = "getNousApiKeyValidationErrorWire")]
pub fn get_nous_api_key_validation_error_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let status: serde_json::Value =
            wire::read_value(r, &S_GET_NOUS_API_KEY_VALIDATION_ERROR_0)?;
        let out = &port::get_nous_api_key_validation_error(status)?;
        wire::write_value(w, out, &S_GET_NOUS_API_KEY_VALIDATION_ERROR_OUT)?;
        Ok(())
    })
}
