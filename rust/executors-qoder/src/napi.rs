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

/// `normalizeMessages`.
#[napi(js_name = "normalizeMessages")]
pub fn normalize_messages(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::normalize_messages(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeContent`.
#[napi(js_name = "normalizeContent")]
pub fn normalize_content(content: String) -> napi::Result<String> {
    run(move || {
        let content = js_bridge::js::from_json(&content)?;
        let out = port::normalize_content(content)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractText`.
#[napi(js_name = "extractText")]
pub fn extract_text(content: String) -> napi::Result<String> {
    run(move || {
        let content = js_bridge::js::from_json(&content)?;
        let out = port::extract_text(content)?;
        js_bridge::js::to_json(&out)
    })
}

/// `lastUserText`.
#[napi(js_name = "lastUserText")]
pub fn last_user_text(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::last_user_text(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stableHash`.
#[napi(js_name = "stableHash")]
pub fn stable_hash(prefix: String, parts: String) -> napi::Result<String> {
    run(move || {
        let prefix = js_bridge::js::from_json(&prefix)?;
        let parts = js_bridge::js::from_json(&parts)?;
        let out = port::stable_hash(prefix, parts)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stableChatRecordId`.
#[napi(js_name = "stableChatRecordId")]
pub fn stable_chat_record_id(
    model: String,
    messages: String,
    tools: String,
    max_tokens: String,
) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let messages = js_bridge::js::from_json(&messages)?;
        let tools = js_bridge::js::from_json(&tools)?;
        let max_tokens = js_bridge::js::from_json(&max_tokens)?;
        let out = port::stable_chat_record_id(model, messages, tools, max_tokens)?;
        js_bridge::js::to_json(&out)
    })
}

/// `truncate`.
#[napi(js_name = "truncate")]
pub fn truncate(s: String, n: String) -> napi::Result<String> {
    run(move || {
        let s = js_bridge::js::from_json(&s)?;
        let n = js_bridge::js::from_json(&n)?;
        let out = port::truncate(s, n)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isBillingBlock`.
#[napi(js_name = "isBillingBlock")]
pub fn is_billing_block(inner: String) -> napi::Result<String> {
    run(move || {
        let inner = js_bridge::js::from_json(&inner)?;
        let out = port::is_billing_block(inner)?;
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

static S_NORMALIZE_MESSAGES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_MESSAGES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeMessages` over the binary wire.
#[napi(js_name = "normalizeMessagesWire")]
pub fn normalize_messages_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_MESSAGES_0)?;
        let out = &port::normalize_messages(messages)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_MESSAGES_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_CONTENT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_CONTENT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeContent` over the binary wire.
#[napi(js_name = "normalizeContentWire")]
pub fn normalize_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_CONTENT_0)?;
        let out = &port::normalize_content(content)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_CONTENT_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_TEXT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_TEXT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractText` over the binary wire.
#[napi(js_name = "extractTextWire")]
pub fn extract_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_TEXT_0)?;
        let out = &port::extract_text(content)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_TEXT_OUT)?;
        Ok(())
    })
}

static S_LAST_USER_TEXT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_LAST_USER_TEXT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `lastUserText` over the binary wire.
#[napi(js_name = "lastUserTextWire")]
pub fn last_user_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_LAST_USER_TEXT_0)?;
        let out = &port::last_user_text(messages)?;
        js_bridge::wire::write_value(w, out, &S_LAST_USER_TEXT_OUT)?;
        Ok(())
    })
}

static S_STABLE_CHAT_RECORD_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STABLE_CHAT_RECORD_ID_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STABLE_CHAT_RECORD_ID_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STABLE_CHAT_RECORD_ID_3: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STABLE_CHAT_RECORD_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stableChatRecordId` over the binary wire.
#[napi(js_name = "stableChatRecordIdWire")]
pub fn stable_chat_record_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_STABLE_CHAT_RECORD_ID_0)?;
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_STABLE_CHAT_RECORD_ID_1)?;
        let tools: serde_json::Value = js_bridge::wire::read_value(r, &S_STABLE_CHAT_RECORD_ID_2)?;
        let max_tokens: serde_json::Value = js_bridge::wire::read_value(r, &S_STABLE_CHAT_RECORD_ID_3)?;
        let out = &port::stable_chat_record_id(model, messages, tools, max_tokens)?;
        js_bridge::wire::write_value(w, out, &S_STABLE_CHAT_RECORD_ID_OUT)?;
        Ok(())
    })
}

static S_TRUNCATE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRUNCATE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TRUNCATE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `truncate` over the binary wire.
#[napi(js_name = "truncateWire")]
pub fn truncate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let s: serde_json::Value = js_bridge::wire::read_value(r, &S_TRUNCATE_0)?;
        let n: serde_json::Value = js_bridge::wire::read_value(r, &S_TRUNCATE_1)?;
        let out = &port::truncate(s, n)?;
        js_bridge::wire::write_value(w, out, &S_TRUNCATE_OUT)?;
        Ok(())
    })
}

static S_IS_BILLING_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_BILLING_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isBillingBlock` over the binary wire.
#[napi(js_name = "isBillingBlockWire")]
pub fn is_billing_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let inner: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_BILLING_BLOCK_0)?;
        let out = &port::is_billing_block(inner)?;
        js_bridge::wire::write_value(w, out, &S_IS_BILLING_BLOCK_OUT)?;
        Ok(())
    })
}
