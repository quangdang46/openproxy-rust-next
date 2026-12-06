//! JS bindings for `open-sse/utils/webCookieAuth.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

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

/// `stripCookieInputPrefix`.
#[napi(js_name = "stripCookieInputPrefix")]
pub fn strip_cookie_input_prefix(raw_value: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let out = port::strip_cookie_input_prefix(raw_value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseJsonCookiesToHeader`.
#[napi(js_name = "parseJsonCookiesToHeader")]
pub fn parse_json_cookies_to_header(raw_value: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let out = port::parse_json_cookies_to_header(raw_value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeCookieHeaderInput`.
#[napi(js_name = "normalizeCookieHeaderInput")]
pub fn normalize_cookie_header_input(raw_value: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let out = port::normalize_cookie_header_input(raw_value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeSessionCookieHeader`.
#[napi(js_name = "normalizeSessionCookieHeader")]
pub fn normalize_session_cookie_header(
    raw_value: String,
    default_cookie_name: String,
) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let default_cookie_name = js_bridge::js::from_json(&default_cookie_name)?;
        let out = port::normalize_session_cookie_header(raw_value, default_cookie_name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toPlaywrightCookies`.
#[napi(js_name = "toPlaywrightCookies")]
pub fn to_playwright_cookies(raw_value: String, default_domain: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let default_domain = js_bridge::js::from_json(&default_domain)?;
        let out = port::to_playwright_cookies(raw_value, default_domain)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractCookieValue`.
#[napi(js_name = "extractCookieValue")]
pub fn extract_cookie_value(raw_value: String, cookie_name: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let cookie_name = js_bridge::js::from_json(&cookie_name)?;
        let out = port::extract_cookie_value(raw_value, cookie_name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildGrokCookieHeader`.
#[napi(js_name = "buildGrokCookieHeader")]
pub fn build_grok_cookie_header(raw_value: String) -> napi::Result<String> {
    run(move || {
        let raw_value = js_bridge::js::from_json(&raw_value)?;
        let out = port::build_grok_cookie_header(raw_value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeSessionCookieHeaders`.
#[napi(js_name = "normalizeSessionCookieHeaders")]
pub fn normalize_session_cookie_headers(
    raw_values: String,
    default_cookie_name: String,
) -> napi::Result<String> {
    run(move || {
        let raw_values = js_bridge::js::from_json(&raw_values)?;
        let default_cookie_name = js_bridge::js::from_json(&default_cookie_name)?;
        let out = port::normalize_session_cookie_headers(raw_values, default_cookie_name)?;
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

static S_STRIP_COOKIE_INPUT_PREFIX_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_COOKIE_INPUT_PREFIX_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stripCookieInputPrefix` over the binary wire.
#[napi(js_name = "stripCookieInputPrefixWire")]
pub fn strip_cookie_input_prefix_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_STRIP_COOKIE_INPUT_PREFIX_0)?;
        let out = &port::strip_cookie_input_prefix(raw_value)?;
        js_bridge::wire::write_value(w, out, &S_STRIP_COOKIE_INPUT_PREFIX_OUT)?;
        Ok(())
    })
}

static S_PARSE_JSON_COOKIES_TO_HEADER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_JSON_COOKIES_TO_HEADER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseJsonCookiesToHeader` over the binary wire.
#[napi(js_name = "parseJsonCookiesToHeaderWire")]
pub fn parse_json_cookies_to_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_JSON_COOKIES_TO_HEADER_0)?;
        let out = &port::parse_json_cookies_to_header(raw_value)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_JSON_COOKIES_TO_HEADER_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_COOKIE_HEADER_INPUT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_COOKIE_HEADER_INPUT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeCookieHeaderInput` over the binary wire.
#[napi(js_name = "normalizeCookieHeaderInputWire")]
pub fn normalize_cookie_header_input_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_COOKIE_HEADER_INPUT_0)?;
        let out = &port::normalize_cookie_header_input(raw_value)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_COOKIE_HEADER_INPUT_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_SESSION_COOKIE_HEADER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SESSION_COOKIE_HEADER_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SESSION_COOKIE_HEADER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeSessionCookieHeader` over the binary wire.
#[napi(js_name = "normalizeSessionCookieHeaderWire")]
pub fn normalize_session_cookie_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value =
            js_bridge::wire::read_value(r, &S_NORMALIZE_SESSION_COOKIE_HEADER_0)?;
        let default_cookie_name: serde_json::Value =
            js_bridge::wire::read_value(r, &S_NORMALIZE_SESSION_COOKIE_HEADER_1)?;
        let out = &port::normalize_session_cookie_header(raw_value, default_cookie_name)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_SESSION_COOKIE_HEADER_OUT)?;
        Ok(())
    })
}

static S_TO_PLAYWRIGHT_COOKIES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_PLAYWRIGHT_COOKIES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_PLAYWRIGHT_COOKIES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toPlaywrightCookies` over the binary wire.
#[napi(js_name = "toPlaywrightCookiesWire")]
pub fn to_playwright_cookies_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_PLAYWRIGHT_COOKIES_0)?;
        let default_domain: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_PLAYWRIGHT_COOKIES_1)?;
        let out = &port::to_playwright_cookies(raw_value, default_domain)?;
        js_bridge::wire::write_value(w, out, &S_TO_PLAYWRIGHT_COOKIES_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_COOKIE_VALUE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_COOKIE_VALUE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_COOKIE_VALUE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractCookieValue` over the binary wire.
#[napi(js_name = "extractCookieValueWire")]
pub fn extract_cookie_value_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_COOKIE_VALUE_0)?;
        let cookie_name: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_COOKIE_VALUE_1)?;
        let out = &port::extract_cookie_value(raw_value, cookie_name)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_COOKIE_VALUE_OUT)?;
        Ok(())
    })
}

static S_BUILD_GROK_COOKIE_HEADER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_GROK_COOKIE_HEADER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildGrokCookieHeader` over the binary wire.
#[napi(js_name = "buildGrokCookieHeaderWire")]
pub fn build_grok_cookie_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_value: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_GROK_COOKIE_HEADER_0)?;
        let out = &port::build_grok_cookie_header(raw_value)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_GROK_COOKIE_HEADER_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_SESSION_COOKIE_HEADERS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SESSION_COOKIE_HEADERS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SESSION_COOKIE_HEADERS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeSessionCookieHeaders` over the binary wire.
#[napi(js_name = "normalizeSessionCookieHeadersWire")]
pub fn normalize_session_cookie_headers_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_values: serde_json::Value =
            js_bridge::wire::read_value(r, &S_NORMALIZE_SESSION_COOKIE_HEADERS_0)?;
        let default_cookie_name: serde_json::Value =
            js_bridge::wire::read_value(r, &S_NORMALIZE_SESSION_COOKIE_HEADERS_1)?;
        let out = &port::normalize_session_cookie_headers(raw_values, default_cookie_name)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_SESSION_COOKIE_HEADERS_OUT)?;
        Ok(())
    })
}
