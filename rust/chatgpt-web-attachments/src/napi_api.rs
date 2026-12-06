//! napi exports — gated behind the `napi` feature so the crate can also
//! be used as a pure rlib dependency (e.g. by chatgpt-web-adapter) without
//! leaking duplicate #[napi] registrations into the consumer cdylib.
//!
//! `dead_code` is allowed: the #[napi] functions are reached through the
//! generated module registration, not by Rust callers.
#![allow(dead_code)]

use napi_derive::napi;

use crate::port;
use js_bridge::wire;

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

/// `isChatGptWebAttachmentContentPart`.
#[napi(js_name = "isChatGptWebAttachmentContentPart")]
pub fn is_chat_gpt_web_attachment_content_part(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = port::is_chat_gpt_web_attachment_content_part(value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractChatGptWebAttachmentSources`.
#[napi(js_name = "extractChatGptWebAttachmentSources")]
pub fn extract_chat_gpt_web_attachment_sources(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::extract_chat_gpt_web_attachment_sources(messages)?;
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

static S_IS_CHAT_GPT_WEB_ATTACHMENT_CONTENT_PART_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_CHAT_GPT_WEB_ATTACHMENT_CONTENT_PART_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isChatGptWebAttachmentContentPart` over the binary wire.
#[napi(js_name = "isChatGptWebAttachmentContentPartWire")]
pub fn is_chat_gpt_web_attachment_content_part_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_CHAT_GPT_WEB_ATTACHMENT_CONTENT_PART_0)?;
        let out = &port::is_chat_gpt_web_attachment_content_part(value)?;
        js_bridge::wire::write_value(w, out, &S_IS_CHAT_GPT_WEB_ATTACHMENT_CONTENT_PART_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_CHAT_GPT_WEB_ATTACHMENT_SOURCES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_CHAT_GPT_WEB_ATTACHMENT_SOURCES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractChatGptWebAttachmentSources` over the binary wire.
#[napi(js_name = "extractChatGptWebAttachmentSourcesWire")]
pub fn extract_chat_gpt_web_attachment_sources_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value =
            js_bridge::wire::read_value(r, &S_EXTRACT_CHAT_GPT_WEB_ATTACHMENT_SOURCES_0)?;
        let out = &port::extract_chat_gpt_web_attachment_sources(messages)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_CHAT_GPT_WEB_ATTACHMENT_SOURCES_OUT)?;
        Ok(())
    })
}
