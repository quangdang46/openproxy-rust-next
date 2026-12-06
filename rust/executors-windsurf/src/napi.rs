//! NAPI bindings for `the JS module`, preserved verbatim from the
//! rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; scheduled for deletion with the
//! feature (see `Cargo.toml`).

use napi_derive::napi;

#[allow(unused_imports)]
use serde_json::Value;

use crate::port;
use js_bridge::wire;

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

/// `resolveWsModelId`.
#[napi(js_name = "resolveWsModelId")]
pub fn resolve_ws_model_id(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::resolve_ws_model_id(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildGetChatMessageRequest`.
#[napi(js_name = "buildGetChatMessageRequest")]
pub fn build_get_chat_message_request(
    api_key: String,
    model: String,
    messages: String,
) -> napi::Result<String> {
    run(move || {
        let api_key = js_bridge::js::from_json(&api_key)?;
        let model = js_bridge::js::from_json(&model)?;
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::build_get_chat_message_request(api_key, model, messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `grpcWebFrame`.
#[napi(js_name = "grpcWebFrame")]
pub fn grpc_web_frame(payload: String) -> napi::Result<String> {
    run(move || {
        let payload = js_bridge::js::from_json(&payload)?;
        let out = port::grpc_web_frame(payload)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeCompletionChunk`.
#[napi(js_name = "decodeCompletionChunk")]
pub fn decode_completion_chunk(buf: String) -> napi::Result<String> {
    run(move || {
        let buf = js_bridge::js::from_json(&buf)?;
        let out = port::decode_completion_chunk(buf)?;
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

static S_RESOLVE_WS_MODEL_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_WS_MODEL_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveWsModelId` over the binary wire.
#[napi(js_name = "resolveWsModelIdWire")]
pub fn resolve_ws_model_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_RESOLVE_WS_MODEL_ID_0)?;
        let out = &port::resolve_ws_model_id(model)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_WS_MODEL_ID_OUT)?;
        Ok(())
    })
}

static S_GRPC_WEB_FRAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GRPC_WEB_FRAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `grpcWebFrame` over the binary wire.
#[napi(js_name = "grpcWebFrameWire")]
pub fn grpc_web_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let payload: serde_json::Value = js_bridge::wire::read_value(r, &S_GRPC_WEB_FRAME_0)?;
        let out = &port::grpc_web_frame(payload)?;
        js_bridge::wire::write_value(w, out, &S_GRPC_WEB_FRAME_OUT)?;
        Ok(())
    })
}

static S_DECODE_COMPLETION_CHUNK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_COMPLETION_CHUNK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeCompletionChunk` over the binary wire.
#[napi(js_name = "decodeCompletionChunkWire")]
pub fn decode_completion_chunk_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let buf: serde_json::Value = js_bridge::wire::read_value(r, &S_DECODE_COMPLETION_CHUNK_0)?;
        let out = &port::decode_completion_chunk(buf)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_COMPLETION_CHUNK_OUT)?;
        Ok(())
    })
}
