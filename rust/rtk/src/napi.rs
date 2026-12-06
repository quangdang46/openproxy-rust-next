//! NAPI bindings for `open-sse/rtk/`, preserved verbatim from the
//! rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; this module is scheduled for
//! deletion with the feature (see `Cargo.toml`).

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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `formatRtkLog`.
#[napi(js_name = "formatRtkLog")]
pub fn format_rtk_log(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = js_bridge::js::from_json(&stats)?;
        let out = port::format_rtk_log(stats)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatHeadroomLog`.
#[napi(js_name = "formatHeadroomLog")]
pub fn format_headroom_log(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = js_bridge::js::from_json(&stats)?;
        let out = port::format_headroom_log(stats)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatHeadroomSizeLog`.
#[napi(js_name = "formatHeadroomSizeLog")]
pub fn format_headroom_size_log(diagnostics: String) -> napi::Result<String> {
    run(move || {
        let diagnostics = js_bridge::js::from_json(&diagnostics)?;
        let out = port::format_headroom_size_log(diagnostics)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isHeadroomPhantomSavings`.
#[napi(js_name = "isHeadroomPhantomSavings")]
pub fn is_headroom_phantom_savings(
    stats: String,
    diagnostics: String,
    min_shrink_ratio: String,
) -> napi::Result<String> {
    run(move || {
        let stats = js_bridge::js::from_json(&stats)?;
        let diagnostics = js_bridge::js::from_json(&diagnostics)?;
        let min_shrink_ratio = js_bridge::js::from_json(&min_shrink_ratio)?;
        let out = port::is_headroom_phantom_savings(stats, diagnostics, min_shrink_ratio)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatPxpipeLog`.
#[napi(js_name = "formatPxpipeLog")]
pub fn format_pxpipe_log(summary: String) -> napi::Result<String> {
    run(move || {
        let summary = js_bridge::js::from_json(&summary)?;
        let out = port::format_pxpipe_log(summary)?;
        js_bridge::js::to_json(&out)
    })
}

/// `autoDetectFilter`.
#[napi(js_name = "autoDetectFilter")]
pub fn auto_detect_filter(text: String) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let out = port::auto_detect_filter(text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `injectCustomPrompt`.
#[napi(js_name = "injectCustomPrompt")]
pub fn inject_custom_prompt(body: String, format: String, text: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let format = js_bridge::js::from_json(&format)?;
        let text = js_bridge::js::from_json(&text)?;
        let out = port::inject_custom_prompt(body, format, text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `compressWithHeadroom`.
#[napi(js_name = "compressWithHeadroom")]
pub async fn compress_with_headroom(body: String, arg1: String) -> napi::Result<String> {
    run_async(async move {
        let mut body = js_bridge::js::from_json(&body)?;
        let arg1 = js_bridge::js::from_json(&arg1)?;
        let (ret, error): (serde_json::Value, Option<String>) = match port::compress_with_headroom(&mut body, arg1).await {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("0".to_string(), serde_json::to_value(&body).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `compressWithPxpipe`.
#[napi(js_name = "compressWithPxpipe")]
pub async fn compress_with_pxpipe(body: String, arg1: String) -> napi::Result<String> {
    run_async(async move {
        let body = js_bridge::js::from_json(&body)?;
        let arg1 = js_bridge::js::from_json(&arg1)?;
        let out = port::compress_with_pxpipe(body, arg1).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `resolveFilter`.
#[napi(js_name = "resolveFilter")]
pub fn resolve_filter(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = port::resolve_filter(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `allFilters`.
#[napi(js_name = "allFilters")]
pub fn all_filters() -> napi::Result<String> {
    run(move || {
        let out = port::all_filters()?;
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

static S_FORMAT_RTK_LOG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_RTK_LOG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatRtkLog` over the binary wire.
#[napi(js_name = "formatRtkLogWire")]
pub fn format_rtk_log_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_RTK_LOG_0)?;
        let out = &port::format_rtk_log(stats)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_RTK_LOG_OUT)?;
        Ok(())
    })
}

static S_FORMAT_HEADROOM_LOG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_HEADROOM_LOG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatHeadroomLog` over the binary wire.
#[napi(js_name = "formatHeadroomLogWire")]
pub fn format_headroom_log_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_HEADROOM_LOG_0)?;
        let out = &port::format_headroom_log(stats)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_HEADROOM_LOG_OUT)?;
        Ok(())
    })
}

static S_FORMAT_HEADROOM_SIZE_LOG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_HEADROOM_SIZE_LOG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatHeadroomSizeLog` over the binary wire.
#[napi(js_name = "formatHeadroomSizeLogWire")]
pub fn format_headroom_size_log_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let diagnostics: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_HEADROOM_SIZE_LOG_0)?;
        let out = &port::format_headroom_size_log(diagnostics)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_HEADROOM_SIZE_LOG_OUT)?;
        Ok(())
    })
}

static S_IS_HEADROOM_PHANTOM_SAVINGS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_HEADROOM_PHANTOM_SAVINGS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_HEADROOM_PHANTOM_SAVINGS_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_HEADROOM_PHANTOM_SAVINGS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isHeadroomPhantomSavings` over the binary wire.
#[napi(js_name = "isHeadroomPhantomSavingsWire")]
pub fn is_headroom_phantom_savings_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_HEADROOM_PHANTOM_SAVINGS_0)?;
        let diagnostics: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_HEADROOM_PHANTOM_SAVINGS_1)?;
        let min_shrink_ratio: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_HEADROOM_PHANTOM_SAVINGS_2)?;
        let out = &port::is_headroom_phantom_savings(stats, diagnostics, min_shrink_ratio)?;
        js_bridge::wire::write_value(w, out, &S_IS_HEADROOM_PHANTOM_SAVINGS_OUT)?;
        Ok(())
    })
}

static S_FORMAT_PXPIPE_LOG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_PXPIPE_LOG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatPxpipeLog` over the binary wire.
#[napi(js_name = "formatPxpipeLogWire")]
pub fn format_pxpipe_log_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let summary: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_PXPIPE_LOG_0)?;
        let out = &port::format_pxpipe_log(summary)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_PXPIPE_LOG_OUT)?;
        Ok(())
    })
}
