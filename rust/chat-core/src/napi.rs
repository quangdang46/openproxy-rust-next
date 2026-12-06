//! JS bindings for `open-sse/handlers/chatCore/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `extractRequestConfig`.
#[napi(js_name = "extractRequestConfig")]
pub fn extract_request_config(body: String, stream: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let stream = js_bridge::js::from_json(&stream)?;
        let out = port::extract_request_config(body, stream)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractUsageFromResponse`.
#[napi(js_name = "extractUsageFromResponse")]
pub fn extract_usage_from_response(response_body: String) -> napi::Result<String> {
    run(move || {
        let response_body = js_bridge::js::from_json(&response_body)?;
        let out = port::extract_usage_from_response(response_body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildRequestDetail`.
#[napi(js_name = "buildRequestDetail")]
pub fn build_request_detail(base: String, overrides: String) -> napi::Result<String> {
    run(move || {
        let base = js_bridge::js::from_json(&base)?;
        let overrides = js_bridge::js::from_json(&overrides)?;
        let out = port::build_request_detail(base, overrides)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatDoneLine`.
#[napi(js_name = "formatDoneLine")]
pub fn format_done_line(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::format_done_line(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `saveUsageStats`.
#[napi(js_name = "saveUsageStats")]
pub fn save_usage_stats(_arg0: String, _stdout: String) -> napi::Result<()> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let _stdout = js_bridge::js::from_json(&_stdout)?;
        port::save_usage_stats(_arg0, _stdout)?;
        Ok(())
    })
}

/// `parseSSEToOpenAIResponse`.
#[napi(js_name = "parseSSEToOpenAIResponse")]
pub fn parse_sse_to_open_ai_response(
    raw_sse: String,
    fallback_model: String,
) -> napi::Result<String> {
    run(move || {
        let raw_sse = js_bridge::js::from_json(&raw_sse)?;
        let fallback_model = js_bridge::js::from_json(&fallback_model)?;
        let out = port::parse_sse_to_open_ai_response(raw_sse, fallback_model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `translateNonStreamingResponse`.
#[napi(js_name = "translateNonStreamingResponse")]
pub fn translate_non_streaming_response(
    response_body: String,
    target_format: String,
    source_format: String,
    custom_tool_names: String,
) -> napi::Result<String> {
    run(move || {
        let response_body = js_bridge::js::from_json(&response_body)?;
        let target_format = js_bridge::js::from_json(&target_format)?;
        let source_format = js_bridge::js::from_json(&source_format)?;
        let custom_tool_names = js_bridge::js::from_json(&custom_tool_names)?;
        let out = port::translate_non_streaming_response(
            response_body,
            target_format,
            source_format,
            custom_tool_names,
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

static S_EXTRACT_REQUEST_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_REQUEST_CONFIG_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_REQUEST_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractRequestConfig` over the binary wire.
#[napi(js_name = "extractRequestConfigWire")]
pub fn extract_request_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: Value = js_bridge::wire::read_value(r, &S_EXTRACT_REQUEST_CONFIG_0)?;
        let stream: Value = js_bridge::wire::read_value(r, &S_EXTRACT_REQUEST_CONFIG_1)?;
        let out = &port::extract_request_config(body, stream)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_REQUEST_CONFIG_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_USAGE_FROM_RESPONSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_USAGE_FROM_RESPONSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractUsageFromResponse` over the binary wire.
#[napi(js_name = "extractUsageFromResponseWire")]
pub fn extract_usage_from_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let response_body: Value = js_bridge::wire::read_value(r, &S_EXTRACT_USAGE_FROM_RESPONSE_0)?;
        let out = &port::extract_usage_from_response(response_body)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_USAGE_FROM_RESPONSE_OUT)?;
        Ok(())
    })
}

static S_BUILD_REQUEST_DETAIL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_REQUEST_DETAIL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildRequestDetail` over the binary wire.
#[napi(js_name = "buildRequestDetailWire")]
pub fn build_request_detail_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let base: Value = js_bridge::wire::read_value(r, &S_BUILD_REQUEST_DETAIL_0)?;
        let overrides: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::build_request_detail(base, overrides)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_REQUEST_DETAIL_OUT)?;
        Ok(())
    })
}

static S_FORMAT_DONE_LINE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_DONE_LINE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatDoneLine` over the binary wire.
#[napi(js_name = "formatDoneLineWire")]
pub fn format_done_line_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: Value = js_bridge::wire::read_value(r, &S_FORMAT_DONE_LINE_0)?;
        let out = &port::format_done_line(arg0)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_DONE_LINE_OUT)?;
        Ok(())
    })
}

static S_PARSE_SSE_TO_OPEN_AI_RESPONSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_SSE_TO_OPEN_AI_RESPONSE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_SSE_TO_OPEN_AI_RESPONSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseSSEToOpenAIResponse` over the binary wire.
#[napi(js_name = "parseSSEToOpenAIResponseWire")]
pub fn parse_sse_to_open_ai_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_sse: Value = js_bridge::wire::read_value(r, &S_PARSE_SSE_TO_OPEN_AI_RESPONSE_0)?;
        let fallback_model: Value = js_bridge::wire::read_value(r, &S_PARSE_SSE_TO_OPEN_AI_RESPONSE_1)?;
        let out = &port::parse_sse_to_open_ai_response(raw_sse, fallback_model)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_SSE_TO_OPEN_AI_RESPONSE_OUT)?;
        Ok(())
    })
}

static S_TRANSLATE_NON_STREAMING_RESPONSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRANSLATE_NON_STREAMING_RESPONSE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRANSLATE_NON_STREAMING_RESPONSE_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRANSLATE_NON_STREAMING_RESPONSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `translateNonStreamingResponse` over the binary wire.
#[napi(js_name = "translateNonStreamingResponseWire")]
pub fn translate_non_streaming_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let response_body: Value = js_bridge::wire::read_value(r, &S_TRANSLATE_NON_STREAMING_RESPONSE_0)?;
        let target_format: Value = js_bridge::wire::read_value(r, &S_TRANSLATE_NON_STREAMING_RESPONSE_1)?;
        let source_format: Value = js_bridge::wire::read_value(r, &S_TRANSLATE_NON_STREAMING_RESPONSE_2)?;
        let custom_tool_names: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::translate_non_streaming_response(
            response_body,
            target_format,
            source_format,
            custom_tool_names,
        )?;
        js_bridge::wire::write_value(w, out, &S_TRANSLATE_NON_STREAMING_RESPONSE_OUT)?;
        Ok(())
    })
}
