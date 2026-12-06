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

/// `parseOpenAIMessages`.
#[napi(js_name = "parseOpenAIMessages")]
pub fn parse_open_ai_messages(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::parse_open_ai_messages(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildQuery`.
#[napi(js_name = "buildQuery")]
pub fn build_query(parsed: String, follow_up_uuid: String, tools: String) -> napi::Result<String> {
    run(move || {
        let parsed = js_bridge::js::from_json(&parsed)?;
        let follow_up_uuid = js_bridge::js::from_json(&follow_up_uuid)?;
        let tools = js_bridge::js::from_json(&tools)?;
        let out = port::build_query(parsed, follow_up_uuid, tools)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildPplxRequestBody`.
#[napi(js_name = "buildPplxRequestBody")]
pub fn build_pplx_request_body(
    query: String,
    mode: String,
    model_pref: String,
    follow_up_uuid: String,
) -> napi::Result<String> {
    run(move || {
        let query = js_bridge::js::from_json(&query)?;
        let mode = js_bridge::js::from_json(&mode)?;
        let model_pref = js_bridge::js::from_json(&model_pref)?;
        let follow_up_uuid = js_bridge::js::from_json(&follow_up_uuid)?;
        let out = port::build_pplx_request_body(query, mode, model_pref, follow_up_uuid)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatToolsHint`.
#[napi(js_name = "formatToolsHint")]
pub fn format_tools_hint(tools: String) -> napi::Result<String> {
    run(move || {
        let tools = js_bridge::js::from_json(&tools)?;
        let out = port::format_tools_hint(tools)?;
        js_bridge::js::to_json(&out)
    })
}

/// `sessionKey`.
#[napi(js_name = "sessionKey")]
pub fn session_key(history: String) -> napi::Result<String> {
    run(move || {
        let history = js_bridge::js::from_json(&history)?;
        let out = port::session_key(history)?;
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

static S_PARSE_OPEN_AI_MESSAGES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_OPEN_AI_MESSAGES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseOpenAIMessages` over the binary wire.
#[napi(js_name = "parseOpenAIMessagesWire")]
pub fn parse_open_ai_messages_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_OPEN_AI_MESSAGES_0)?;
        let out = &port::parse_open_ai_messages(messages)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_OPEN_AI_MESSAGES_OUT)?;
        Ok(())
    })
}

static S_BUILD_QUERY_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_QUERY_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_QUERY_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_QUERY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildQuery` over the binary wire.
#[napi(js_name = "buildQueryWire")]
pub fn build_query_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let parsed: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_QUERY_0)?;
        let follow_up_uuid: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_QUERY_1)?;
        let tools: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_QUERY_2)?;
        let out = &port::build_query(parsed, follow_up_uuid, tools)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_QUERY_OUT)?;
        Ok(())
    })
}

static S_FORMAT_TOOLS_HINT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_TOOLS_HINT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatToolsHint` over the binary wire.
#[napi(js_name = "formatToolsHintWire")]
pub fn format_tools_hint_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_TOOLS_HINT_0)?;
        let out = &port::format_tools_hint(tools)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_TOOLS_HINT_OUT)?;
        Ok(())
    })
}

static S_SESSION_KEY_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SESSION_KEY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `sessionKey` over the binary wire.
#[napi(js_name = "sessionKeyWire")]
pub fn session_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let history: serde_json::Value = js_bridge::wire::read_value(r, &S_SESSION_KEY_0)?;
        let out = &port::session_key(history)?;
        js_bridge::wire::write_value(w, out, &S_SESSION_KEY_OUT)?;
        Ok(())
    })
}
