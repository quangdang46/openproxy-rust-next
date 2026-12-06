//! NAPI bridge for `src/mitm/` — transition-only, compiled under the
//! `napi-compat` feature. Kept verbatim from the scaffold lib.rs so
//! `index.cjs` keeps working during the JS→Rust transition.

use napi_derive::napi;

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

/// `rewriteAntigravityUserAgent`.
#[napi(js_name = "rewriteAntigravityUserAgent")]
pub fn rewrite_antigravity_user_agent(user_agent: String, version: String) -> napi::Result<String> {
    run(move || {
        let user_agent = js_bridge::js::from_json(&user_agent)?;
        let version = js_bridge::js::from_json(&version)?;
        let out = crate::port::rewrite_antigravity_user_agent(user_agent, version)?;
        js_bridge::js::to_json(&out)
    })
}

/// `applyAntigravityIdeVersionOverride`.
#[napi(js_name = "applyAntigravityIdeVersionOverride")]
pub fn apply_antigravity_ide_version_override(
    body_buffer: String,
    headers: String,
    request_url: String,
) -> napi::Result<String> {
    run(move || {
        let body_buffer = js_bridge::js::from_json(&body_buffer)?;
        let headers = js_bridge::js::from_json(&headers)?;
        let request_url = js_bridge::js::from_json(&request_url)?;
        let out = crate::port::apply_antigravity_ide_version_override(body_buffer, headers, request_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getToolForHost`.
#[napi(js_name = "getToolForHost")]
pub fn get_tool_for_host(host: String) -> napi::Result<String> {
    run(move || {
        let host = js_bridge::js::from_json(&host)?;
        let out = crate::port::get_tool_for_host(host)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isChatRequest`.
#[napi(js_name = "isChatRequest")]
pub fn is_chat_request(tool: String, req: String) -> napi::Result<String> {
    run(move || {
        let tool = js_bridge::js::from_json(&tool)?;
        let req = js_bridge::js::from_json(&req)?;
        let out = crate::port::is_chat_request(tool, req)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractModel`.
#[napi(js_name = "extractModel")]
pub fn extract_model(url: String, body: String) -> napi::Result<String> {
    run(move || {
        let url = js_bridge::js::from_json(&url)?;
        let body = js_bridge::js::from_json(&body)?;
        let out = crate::port::extract_model(url, body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `quotePs`.
#[napi(js_name = "quotePs")]
pub fn quote_ps(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = crate::port::quote_ps(value)?;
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
    f: impl FnOnce(&mut crate::wire::Reader, &mut crate::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = crate::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut crate::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: crate::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(crate::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = crate::wire::Writer::default();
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

static S_REWRITE_ANTIGRAVITY_USER_AGENT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_REWRITE_ANTIGRAVITY_USER_AGENT_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_REWRITE_ANTIGRAVITY_USER_AGENT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `rewriteAntigravityUserAgent` over the binary wire.
#[napi(js_name = "rewriteAntigravityUserAgentWire")]
pub fn rewrite_antigravity_user_agent_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let user_agent: serde_json::Value =
            crate::wire::read_value(r, &S_REWRITE_ANTIGRAVITY_USER_AGENT_0)?;
        let version: serde_json::Value = crate::wire::read_value(r, &S_REWRITE_ANTIGRAVITY_USER_AGENT_1)?;
        let out = &crate::port::rewrite_antigravity_user_agent(user_agent, version)?;
        crate::wire::write_value(w, out, &S_REWRITE_ANTIGRAVITY_USER_AGENT_OUT)?;
        Ok(())
    })
}

static S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_2: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `applyAntigravityIdeVersionOverride` over the binary wire.
#[napi(js_name = "applyAntigravityIdeVersionOverrideWire")]
pub fn apply_antigravity_ide_version_override_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body_buffer: serde_json::Value =
            crate::wire::read_value(r, &S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_0)?;
        let headers: serde_json::Value =
            crate::wire::read_value(r, &S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_1)?;
        let request_url: serde_json::Value =
            crate::wire::read_value(r, &S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_2)?;
        let out = &crate::port::apply_antigravity_ide_version_override(body_buffer, headers, request_url)?;
        crate::wire::write_value(w, out, &S_APPLY_ANTIGRAVITY_IDE_VERSION_OVERRIDE_OUT)?;
        Ok(())
    })
}

static S_GET_TOOL_FOR_HOST_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_TOOL_FOR_HOST_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getToolForHost` over the binary wire.
#[napi(js_name = "getToolForHostWire")]
pub fn get_tool_for_host_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let host: serde_json::Value = crate::wire::read_value(r, &S_GET_TOOL_FOR_HOST_0)?;
        let out = &crate::port::get_tool_for_host(host)?;
        crate::wire::write_value(w, out, &S_GET_TOOL_FOR_HOST_OUT)?;
        Ok(())
    })
}

static S_IS_CHAT_REQUEST_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_IS_CHAT_REQUEST_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_IS_CHAT_REQUEST_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `isChatRequest` over the binary wire.
#[napi(js_name = "isChatRequestWire")]
pub fn is_chat_request_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tool: serde_json::Value = crate::wire::read_value(r, &S_IS_CHAT_REQUEST_0)?;
        let req: serde_json::Value = crate::wire::read_value(r, &S_IS_CHAT_REQUEST_1)?;
        let out = &crate::port::is_chat_request(tool, req)?;
        crate::wire::write_value(w, out, &S_IS_CHAT_REQUEST_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_MODEL_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_EXTRACT_MODEL_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_EXTRACT_MODEL_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `extractModel` over the binary wire.
#[napi(js_name = "extractModelWire")]
pub fn extract_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = crate::wire::read_value(r, &S_EXTRACT_MODEL_0)?;
        let body: serde_json::Value = crate::wire::read_value(r, &S_EXTRACT_MODEL_1)?;
        let out = &crate::port::extract_model(url, body)?;
        crate::wire::write_value(w, out, &S_EXTRACT_MODEL_OUT)?;
        Ok(())
    })
}

static S_QUOTE_PS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_QUOTE_PS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `quotePs` over the binary wire.
#[napi(js_name = "quotePsWire")]
pub fn quote_ps_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = crate::wire::read_value(r, &S_QUOTE_PS_0)?;
        let out = &crate::port::quote_ps(value)?;
        crate::wire::write_value(w, out, &S_QUOTE_PS_OUT)?;
        Ok(())
    })
}
