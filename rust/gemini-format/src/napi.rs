//! JS bindings for `open-sse/translator/formats/gemini.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `convertOpenAIContentToParts`.
#[napi(js_name = "convertOpenAIContentToParts")]
pub fn convert_open_ai_content_to_parts(content: String) -> napi::Result<String> {
    run(move || {
        let content = js_bridge::js::from_json(&content)?;
        let out = port::convert_open_ai_content_to_parts(content)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractTextContent`.
#[napi(js_name = "extractTextContent")]
pub fn extract_text_content(content: String, separator: Option<String>) -> napi::Result<String> {
    run(move || {
        let content = js_bridge::js::from_json(&content)?;
        let out = port::extract_text_content(content, separator)?;
        js_bridge::js::to_json(&out)
    })
}

/// `tryParseJSON`.
#[napi(js_name = "tryParseJSON")]
pub fn try_parse_json(str: String) -> napi::Result<String> {
    run(move || {
        let str = js_bridge::js::from_json(&str)?;
        let out = port::try_parse_json(str)?;
        js_bridge::js::to_json(&out)
    })
}

/// `cleanJSONSchemaForAntigravity`.
#[napi(js_name = "cleanJSONSchemaForAntigravity")]
pub fn clean_json_schema_for_antigravity(schema: String) -> napi::Result<String> {
    run(move || {
        let schema = js_bridge::js::from_json(&schema)?;
        let out = port::clean_json_schema_for_antigravity(schema)?;
        js_bridge::js::to_json(&out)
    })
}

/// `sanitizeFunctionResponsePayload`.
#[napi(js_name = "sanitizeFunctionResponsePayload")]
pub fn sanitize_function_response_payload(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = port::sanitize_function_response_payload(value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeGeminiContents`.
#[napi(js_name = "normalizeGeminiContents")]
pub fn normalize_gemini_contents(contents: String, model: String) -> napi::Result<String> {
    run(move || {
        let contents = js_bridge::js::from_json(&contents)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = port::normalize_gemini_contents(contents, model)?;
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

static S_CONVERT_OPEN_AI_CONTENT_TO_PARTS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CONVERT_OPEN_AI_CONTENT_TO_PARTS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `convertOpenAIContentToParts` over the binary wire.
#[napi(js_name = "convertOpenAIContentToPartsWire")]
pub fn convert_open_ai_content_to_parts_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: serde_json::Value =
            js_bridge::wire::read_value(r, &S_CONVERT_OPEN_AI_CONTENT_TO_PARTS_0)?;
        let out = &port::convert_open_ai_content_to_parts(content)?;
        js_bridge::wire::write_value(w, out, &S_CONVERT_OPEN_AI_CONTENT_TO_PARTS_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_TEXT_CONTENT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_TEXT_CONTENT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractTextContent` over the binary wire.
#[napi(js_name = "extractTextContentWire")]
pub fn extract_text_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_TEXT_CONTENT_0)?;
        let separator: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::extract_text_content(content, separator)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_TEXT_CONTENT_OUT)?;
        Ok(())
    })
}

static S_TRY_PARSE_JSON_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRY_PARSE_JSON_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `tryParseJSON` over the binary wire.
#[napi(js_name = "tryParseJSONWire")]
pub fn try_parse_json_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = js_bridge::wire::read_value(r, &S_TRY_PARSE_JSON_0)?;
        let out = &port::try_parse_json(str)?;
        js_bridge::wire::write_value(w, out, &S_TRY_PARSE_JSON_OUT)?;
        Ok(())
    })
}

static S_CLEAN_JSON_SCHEMA_FOR_ANTIGRAVITY_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CLEAN_JSON_SCHEMA_FOR_ANTIGRAVITY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `cleanJSONSchemaForAntigravity` over the binary wire.
#[napi(js_name = "cleanJSONSchemaForAntigravityWire")]
pub fn clean_json_schema_for_antigravity_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let schema: serde_json::Value =
            js_bridge::wire::read_value(r, &S_CLEAN_JSON_SCHEMA_FOR_ANTIGRAVITY_0)?;
        let out = &port::clean_json_schema_for_antigravity(schema)?;
        js_bridge::wire::write_value(w, out, &S_CLEAN_JSON_SCHEMA_FOR_ANTIGRAVITY_OUT)?;
        Ok(())
    })
}

static S_SANITIZE_FUNCTION_RESPONSE_PAYLOAD_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SANITIZE_FUNCTION_RESPONSE_PAYLOAD_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `sanitizeFunctionResponsePayload` over the binary wire.
#[napi(js_name = "sanitizeFunctionResponsePayloadWire")]
pub fn sanitize_function_response_payload_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value =
            js_bridge::wire::read_value(r, &S_SANITIZE_FUNCTION_RESPONSE_PAYLOAD_0)?;
        let out = &port::sanitize_function_response_payload(value)?;
        js_bridge::wire::write_value(w, out, &S_SANITIZE_FUNCTION_RESPONSE_PAYLOAD_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_GEMINI_CONTENTS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_GEMINI_CONTENTS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeGeminiContents` over the binary wire.
#[napi(js_name = "normalizeGeminiContentsWire")]
pub fn normalize_gemini_contents_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let contents: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_GEMINI_CONTENTS_0)?;
        let model: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::normalize_gemini_contents(contents, model)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_GEMINI_CONTENTS_OUT)?;
        Ok(())
    })
}
