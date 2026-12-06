//! JS bindings for `open-sse/providers/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

use crate::{port, wire};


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

/// `wantsThinkingSummaries`.
#[napi(js_name = "wantsThinkingSummaries")]
pub fn wants_thinking_summaries(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::wants_thinking_summaries(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `selectAnthropicBeta`.
#[napi(js_name = "selectAnthropicBeta")]
pub fn select_anthropic_beta(model: Option<String>, body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::select_anthropic_beta(model, body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveProvider`.
#[napi(js_name = "resolveProvider")]
pub fn resolve_provider(entry: String) -> napi::Result<String> {
    run(move || {
        let entry = js_bridge::js::from_json(&entry)?;
        let out = port::resolve_provider(entry)?;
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
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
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

static S_WANTS_THINKING_SUMMARIES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_WANTS_THINKING_SUMMARIES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `wantsThinkingSummaries` over the binary wire.
#[napi(js_name = "wantsThinkingSummariesWire")]
pub fn wants_thinking_summaries_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_WANTS_THINKING_SUMMARIES_0)?;
        let out = &port::wants_thinking_summaries(body)?;
        js_bridge::wire::write_value(w, out, &S_WANTS_THINKING_SUMMARIES_OUT)?;
        Ok(())
    })
}

static S_SELECT_ANTHROPIC_BETA_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `selectAnthropicBeta` over the binary wire.
#[napi(js_name = "selectAnthropicBetaWire")]
pub fn select_anthropic_beta_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: Option<String> = r.opt_js(|r| r.string16())?;
        let body: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::select_anthropic_beta(model, body)?;
        js_bridge::wire::write_value(w, out, &S_SELECT_ANTHROPIC_BETA_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveProvider` over the binary wire.
#[napi(js_name = "resolveProviderWire")]
pub fn resolve_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let entry: serde_json::Value = js_bridge::wire::read_value(r, &S_RESOLVE_PROVIDER_0)?;
        let out = &port::resolve_provider(entry)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_PROVIDER_OUT)?;
        Ok(())
    })
}
