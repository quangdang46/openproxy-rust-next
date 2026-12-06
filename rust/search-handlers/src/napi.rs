//! NAPI bindings for `open-sse/handlers/search/`, preserved verbatim from the
//! rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; scheduled for deletion with the
//! feature (see `Cargo.toml`).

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

/// `parseDomainFilter`.
#[napi(js_name = "parseDomainFilter")]
pub fn parse_domain_filter(domain_filter: String) -> napi::Result<String> {
    run(move || {
        let domain_filter = js_bridge::js::from_json(&domain_filter)?;
        let out = port::parse_domain_filter(domain_filter)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toPageNumber`.
#[napi(js_name = "toPageNumber")]
pub fn to_page_number(
    offset: Option<f64>,
    max_results: f64,
) -> napi::Result<napi::bindgen_prelude::Either<f64, ()>> {
    run(move || {
        let out = port::to_page_number(offset, max_results)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `handleChatSearch`.
#[napi(js_name = "handleChatSearch")]
pub async fn handle_chat_search(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::handle_chat_search(arg0).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `handleSearchCore`.
#[napi(js_name = "handleSearchCore")]
pub async fn handle_search_core(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::handle_search_core(arg0).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `normalizeSearchResponse`.
#[napi(js_name = "normalizeSearchResponse")]
pub fn normalize_search_response(
    provider_id: String,
    data: String,
    query: String,
    search_type: String,
) -> napi::Result<String> {
    run(move || {
        let provider_id = js_bridge::js::from_json(&provider_id)?;
        let data = js_bridge::js::from_json(&data)?;
        let query = js_bridge::js::from_json(&query)?;
        let search_type = js_bridge::js::from_json(&search_type)?;
        let out = port::normalize_search_response(provider_id, data, query, search_type)?;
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

static S_PARSE_DOMAIN_FILTER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Obj(&[
    ("includes", js_bridge::wire::Schema::List(&js_bridge::wire::Schema::Str16)),
    ("excludes", js_bridge::wire::Schema::List(&js_bridge::wire::Schema::Str16)),
]);

/// `parseDomainFilter` over the binary wire.
#[napi(js_name = "parseDomainFilterWire")]
pub fn parse_domain_filter_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let domain_filter: Option<Vec<String>> = r.opt_js(|r| r.list(|r| r.string16()))?;
        let out = &port::parse_domain_filter(domain_filter)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_DOMAIN_FILTER_OUT)?;
        Ok(())
    })
}

/// `toPageNumber` over the binary wire.
#[napi(js_name = "toPageNumberWire")]
pub fn to_page_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let offset: Option<f64> = r.opt_js(|r| r.f64())?;
        let max_results: f64 = r.f64()?;
        let out = &port::to_page_number(offset, max_results)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

static S_NORMALIZE_SEARCH_RESPONSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SEARCH_RESPONSE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SEARCH_RESPONSE_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SEARCH_RESPONSE_3: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_SEARCH_RESPONSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Obj(&[
    ("results", js_bridge::wire::Schema::Dyn),
    ("totalResults", js_bridge::wire::Schema::OptJs(&js_bridge::wire::Schema::Num)),
    ("pagination", js_bridge::wire::Schema::Dyn),
]);

/// `normalizeSearchResponse` over the binary wire.
#[napi(js_name = "normalizeSearchResponseWire")]
pub fn normalize_search_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider_id: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_SEARCH_RESPONSE_0)?;
        let data: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_SEARCH_RESPONSE_1)?;
        let query: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_SEARCH_RESPONSE_2)?;
        let search_type: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_SEARCH_RESPONSE_3)?;
        let out = &port::normalize_search_response(provider_id, data, query, search_type)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_SEARCH_RESPONSE_OUT)?;
        Ok(())
    })
}
