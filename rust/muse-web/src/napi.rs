//! JS bindings for `open-sse/executors/muse-web/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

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

/// `fillInputScript`.
#[napi(js_name = "fillInputScript")]
pub fn fill_input_script(text: String) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let out = port::fill_input_script(text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `attachFileScript`.
#[napi(js_name = "attachFileScript")]
pub fn attach_file_script(b64: String, mime: String, filename: String) -> napi::Result<String> {
    run(move || {
        let b64 = js_bridge::js::from_json(&b64)?;
        let mime = js_bridge::js::from_json(&mime)?;
        let filename = js_bridge::js::from_json(&filename)?;
        let out = port::attach_file_script(b64, mime, filename)?;
        js_bridge::js::to_json(&out)
    })
}

/// `fetchAsBase64Script`.
#[napi(js_name = "fetchAsBase64Script")]
pub fn fetch_as_base64_script(url: String) -> napi::Result<String> {
    run(move || {
        let url = js_bridge::js::from_json(&url)?;
        let out = port::fetch_as_base64_script(url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseCookiePairs`.
#[napi(js_name = "parseCookiePairs")]
pub fn parse_cookie_pairs(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = js_bridge::js::from_json(&raw)?;
        let out = port::parse_cookie_pairs(raw)?;
        js_bridge::js::to_json(&out)
    })
}

/// `cookieHeaderOf`.
#[napi(js_name = "cookieHeaderOf")]
pub fn cookie_header_of(pairs: String) -> napi::Result<String> {
    run(move || {
        let pairs = js_bridge::js::from_json(&pairs)?;
        let out = port::cookie_header_of(pairs)?;
        js_bridge::js::to_json(&out)
    })
}

/// `missingSessionCookies`.
#[napi(js_name = "missingSessionCookies")]
pub fn missing_session_cookies(pairs: String) -> napi::Result<String> {
    run(move || {
        let pairs = js_bridge::js::from_json(&pairs)?;
        let out = port::missing_session_cookies(pairs)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toMuseCookies`.
#[napi(js_name = "toMuseCookies")]
pub fn to_muse_cookies(header: String) -> napi::Result<String> {
    run(move || {
        let header = js_bridge::js::from_json(&header)?;
        let out = port::to_muse_cookies(header)?;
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

static S_FILL_INPUT_SCRIPT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FILL_INPUT_SCRIPT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `fillInputScript` over the binary wire.
#[napi(js_name = "fillInputScriptWire")]
pub fn fill_input_script_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: serde_json::Value = js_bridge::wire::read_value(r, &S_FILL_INPUT_SCRIPT_0)?;
        let out = &port::fill_input_script(text)?;
        js_bridge::wire::write_value(w, out, &S_FILL_INPUT_SCRIPT_OUT)?;
        Ok(())
    })
}

static S_ATTACH_FILE_SCRIPT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ATTACH_FILE_SCRIPT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ATTACH_FILE_SCRIPT_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ATTACH_FILE_SCRIPT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `attachFileScript` over the binary wire.
#[napi(js_name = "attachFileScriptWire")]
pub fn attach_file_script_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let b64: serde_json::Value = js_bridge::wire::read_value(r, &S_ATTACH_FILE_SCRIPT_0)?;
        let mime: serde_json::Value = js_bridge::wire::read_value(r, &S_ATTACH_FILE_SCRIPT_1)?;
        let filename: serde_json::Value = js_bridge::wire::read_value(r, &S_ATTACH_FILE_SCRIPT_2)?;
        let out = &port::attach_file_script(b64, mime, filename)?;
        js_bridge::wire::write_value(w, out, &S_ATTACH_FILE_SCRIPT_OUT)?;
        Ok(())
    })
}

static S_FETCH_AS_BASE64_SCRIPT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FETCH_AS_BASE64_SCRIPT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `fetchAsBase64Script` over the binary wire.
#[napi(js_name = "fetchAsBase64ScriptWire")]
pub fn fetch_as_base64_script_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = js_bridge::wire::read_value(r, &S_FETCH_AS_BASE64_SCRIPT_0)?;
        let out = &port::fetch_as_base64_script(url)?;
        js_bridge::wire::write_value(w, out, &S_FETCH_AS_BASE64_SCRIPT_OUT)?;
        Ok(())
    })
}

static S_PARSE_COOKIE_PAIRS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_COOKIE_PAIRS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseCookiePairs` over the binary wire.
#[napi(js_name = "parseCookiePairsWire")]
pub fn parse_cookie_pairs_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_COOKIE_PAIRS_0)?;
        let out = &port::parse_cookie_pairs(raw)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_COOKIE_PAIRS_OUT)?;
        Ok(())
    })
}

static S_COOKIE_HEADER_OF_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_COOKIE_HEADER_OF_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `cookieHeaderOf` over the binary wire.
#[napi(js_name = "cookieHeaderOfWire")]
pub fn cookie_header_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pairs: serde_json::Value = js_bridge::wire::read_value(r, &S_COOKIE_HEADER_OF_0)?;
        let out = &port::cookie_header_of(pairs)?;
        js_bridge::wire::write_value(w, out, &S_COOKIE_HEADER_OF_OUT)?;
        Ok(())
    })
}

static S_MISSING_SESSION_COOKIES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MISSING_SESSION_COOKIES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `missingSessionCookies` over the binary wire.
#[napi(js_name = "missingSessionCookiesWire")]
pub fn missing_session_cookies_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pairs: serde_json::Value = js_bridge::wire::read_value(r, &S_MISSING_SESSION_COOKIES_0)?;
        let out = &port::missing_session_cookies(pairs)?;
        js_bridge::wire::write_value(w, out, &S_MISSING_SESSION_COOKIES_OUT)?;
        Ok(())
    })
}

static S_TO_MUSE_COOKIES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_MUSE_COOKIES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toMuseCookies` over the binary wire.
#[napi(js_name = "toMuseCookiesWire")]
pub fn to_muse_cookies_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let header: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_MUSE_COOKIES_0)?;
        let out = &port::to_muse_cookies(header)?;
        js_bridge::wire::write_value(w, out, &S_TO_MUSE_COOKIES_OUT)?;
        Ok(())
    })
}
