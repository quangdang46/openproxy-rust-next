//! NAPI bindings for `rust/executors-codex/oracle.mjs`, preserved from the
//! rust-anything scaffold for the `napi-compat` transition feature. Generated
//! code — do not extend; scheduled for deletion with the feature
//! (see `Cargo.toml`).

use napi_derive::napi;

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

/// `isCodexResponsesLiteModel`.
#[napi(js_name = "isCodexResponsesLiteModel")]
pub fn is_codex_responses_lite_model(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::is_codex_responses_lite_model(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `convertSystemToDeveloperRole`.
#[napi(js_name = "convertSystemToDeveloperRole")]
pub fn convert_system_to_developer_role(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::convert_system_to_developer_role(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stripStoredItemReferences`.
#[napi(js_name = "stripStoredItemReferences")]
pub fn strip_stored_item_references(
    body: String,
    preserve_lite_prefix: Option<bool>,
) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::strip_stored_item_references(body, preserve_lite_prefix)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeCodexTools`.
#[napi(js_name = "normalizeCodexTools")]
pub fn normalize_codex_tools(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::normalize_codex_tools(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `findNestedMessage`.
#[napi(js_name = "findNestedMessage")]
pub fn find_nested_message(value: String, depth: Option<f64>) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = port::find_nested_message(value, depth)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractSseErrorMessage`.
#[napi(js_name = "extractSseErrorMessage")]
pub fn extract_sse_error_message(text: String, fallback: String) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let fallback = js_bridge::js::from_json(&fallback)?;
        let out = port::extract_sse_error_message(text, fallback)?;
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

static S_IS_CODEX_RESPONSES_LITE_MODEL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_CODEX_RESPONSES_LITE_MODEL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isCodexResponsesLiteModel` over the binary wire.
#[napi(js_name = "isCodexResponsesLiteModelWire")]
pub fn is_codex_responses_lite_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_CODEX_RESPONSES_LITE_MODEL_0)?;
        let out = &port::is_codex_responses_lite_model(model)?;
        js_bridge::wire::write_value(w, out, &S_IS_CODEX_RESPONSES_LITE_MODEL_OUT)?;
        Ok(())
    })
}

static S_CONVERT_SYSTEM_TO_DEVELOPER_ROLE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CONVERT_SYSTEM_TO_DEVELOPER_ROLE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `convertSystemToDeveloperRole` over the binary wire.
#[napi(js_name = "convertSystemToDeveloperRoleWire")]
pub fn convert_system_to_developer_role_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_CONVERT_SYSTEM_TO_DEVELOPER_ROLE_0)?;
        let out = &port::convert_system_to_developer_role(body)?;
        js_bridge::wire::write_value(w, out, &S_CONVERT_SYSTEM_TO_DEVELOPER_ROLE_OUT)?;
        Ok(())
    })
}

static S_STRIP_STORED_ITEM_REFERENCES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_STORED_ITEM_REFERENCES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stripStoredItemReferences` over the binary wire.
#[napi(js_name = "stripStoredItemReferencesWire")]
pub fn strip_stored_item_references_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_STRIP_STORED_ITEM_REFERENCES_0)?;
        let preserve_lite_prefix: Option<bool> = r.opt_js(|r| r.bool())?;
        let out = &port::strip_stored_item_references(body, preserve_lite_prefix)?;
        js_bridge::wire::write_value(w, out, &S_STRIP_STORED_ITEM_REFERENCES_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_CODEX_TOOLS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_CODEX_TOOLS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeCodexTools` over the binary wire.
#[napi(js_name = "normalizeCodexToolsWire")]
pub fn normalize_codex_tools_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_CODEX_TOOLS_0)?;
        let out = &port::normalize_codex_tools(body)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_CODEX_TOOLS_OUT)?;
        Ok(())
    })
}

static S_FIND_NESTED_MESSAGE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FIND_NESTED_MESSAGE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `findNestedMessage` over the binary wire.
#[napi(js_name = "findNestedMessageWire")]
pub fn find_nested_message_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = js_bridge::wire::read_value(r, &S_FIND_NESTED_MESSAGE_0)?;
        let depth: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::find_nested_message(value, depth)?;
        js_bridge::wire::write_value(w, out, &S_FIND_NESTED_MESSAGE_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_SSE_ERROR_MESSAGE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_SSE_ERROR_MESSAGE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_SSE_ERROR_MESSAGE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractSseErrorMessage` over the binary wire.
#[napi(js_name = "extractSseErrorMessageWire")]
pub fn extract_sse_error_message_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_SSE_ERROR_MESSAGE_0)?;
        let fallback: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_SSE_ERROR_MESSAGE_1)?;
        let out = &port::extract_sse_error_message(text, fallback)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_SSE_ERROR_MESSAGE_OUT)?;
        Ok(())
    })
}
