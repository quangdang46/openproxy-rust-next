//! JS bindings for `open-sse/utils/stream.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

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

/// `createSSEStream`.
#[napi(js_name = "createSSEStream")]
pub fn create_sse_stream(options: String) -> napi::Result<String> {
    run(move || {
        let options = js_bridge::js::from_json(&options)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::create_sse_stream(options, &mut stdout) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `createSSETransformStreamWithLogger`.
#[napi(js_name = "createSSETransformStreamWithLogger")]
pub fn create_sse_transform_stream_with_logger(
    target_format: String,
    source_format: String,
    provider: String,
    req_logger: String,
    tool_name_map: String,
    model: String,
    connection_id: String,
    body: String,
    on_stream_complete: String,
    api_key: String,
    custom_tool_names: String,
    credentials: String,
) -> napi::Result<String> {
    run(move || {
        let target_format = js_bridge::js::from_json(&target_format)?;
        let source_format = js_bridge::js::from_json(&source_format)?;
        let provider = js_bridge::js::from_json(&provider)?;
        let req_logger = js_bridge::js::from_json(&req_logger)?;
        let tool_name_map = js_bridge::js::from_json(&tool_name_map)?;
        let model = js_bridge::js::from_json(&model)?;
        let connection_id = js_bridge::js::from_json(&connection_id)?;
        let body = js_bridge::js::from_json(&body)?;
        let on_stream_complete = js_bridge::js::from_json(&on_stream_complete)?;
        let api_key = js_bridge::js::from_json(&api_key)?;
        let custom_tool_names = js_bridge::js::from_json(&custom_tool_names)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = port::create_sse_transform_stream_with_logger(
            target_format,
            source_format,
            provider,
            req_logger,
            tool_name_map,
            model,
            connection_id,
            body,
            on_stream_complete,
            api_key,
            custom_tool_names,
            credentials,
        )?;
        js_bridge::js::to_json(&out)
    })
}

/// `createPassthroughStreamWithLogger`.
#[napi(js_name = "createPassthroughStreamWithLogger")]
pub fn create_passthrough_stream_with_logger(
    provider: String,
    req_logger: String,
    model: String,
    connection_id: String,
    body: String,
    on_stream_complete: String,
    api_key: String,
    tool_name_map: String,
) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let req_logger = js_bridge::js::from_json(&req_logger)?;
        let model = js_bridge::js::from_json(&model)?;
        let connection_id = js_bridge::js::from_json(&connection_id)?;
        let body = js_bridge::js::from_json(&body)?;
        let on_stream_complete = js_bridge::js::from_json(&on_stream_complete)?;
        let api_key = js_bridge::js::from_json(&api_key)?;
        let tool_name_map = js_bridge::js::from_json(&tool_name_map)?;
        let out = port::create_passthrough_stream_with_logger(
            provider,
            req_logger,
            model,
            connection_id,
            body,
            on_stream_complete,
            api_key,
            tool_name_map,
        )?;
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

static S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `createSSETransformStreamWithLogger` over the binary wire.
#[napi(js_name = "createSSETransformStreamWithLoggerWire")]
pub fn create_sse_transform_stream_with_logger_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target_format: serde_json::Value =
            js_bridge::wire::read_value(r, &S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_0)?;
        let source_format: serde_json::Value =
            js_bridge::wire::read_value(r, &S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_1)?;
        let provider: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let req_logger: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let tool_name_map: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let model: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let connection_id: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let body: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let on_stream_complete: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let api_key: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let custom_tool_names: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let credentials: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::create_sse_transform_stream_with_logger(
            target_format,
            source_format,
            provider,
            req_logger,
            tool_name_map,
            model,
            connection_id,
            body,
            on_stream_complete,
            api_key,
            custom_tool_names,
            credentials,
        )?;
        js_bridge::wire::write_value(w, out, &S_CREATE_SSE_TRANSFORM_STREAM_WITH_LOGGER_OUT)?;
        Ok(())
    })
}

static S_CREATE_PASSTHROUGH_STREAM_WITH_LOGGER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `createPassthroughStreamWithLogger` over the binary wire.
#[napi(js_name = "createPassthroughStreamWithLoggerWire")]
pub fn create_passthrough_stream_with_logger_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let req_logger: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let model: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let connection_id: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let body: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let on_stream_complete: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let api_key: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let tool_name_map: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::create_passthrough_stream_with_logger(
            provider,
            req_logger,
            model,
            connection_id,
            body,
            on_stream_complete,
            api_key,
            tool_name_map,
        )?;
        js_bridge::wire::write_value(w, out, &S_CREATE_PASSTHROUGH_STREAM_WITH_LOGGER_OUT)?;
        Ok(())
    })
}