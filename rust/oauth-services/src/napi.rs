//! JS bindings for `src/lib/oauth/services/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `buildKimchiAuthUrl`.
#[napi(js_name = "buildKimchiAuthUrl")]
pub fn build_kimchi_auth_url(callback_url: String, state: String) -> napi::Result<String> {
    run(move || {
        let callback_url = js_bridge::js::from_json(&callback_url)?;
        let state = js_bridge::js::from_json(&state)?;
        let out = port::build_kimchi_auth_url(callback_url, state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `generateState`.
#[napi(js_name = "generateState")]
pub fn generate_state() -> napi::Result<String> {
    run(move || {
        let out = port::generate_state()?;
        js_bridge::js::to_json(&out)
    })
}

/// `getResolvedSession`.
#[napi(js_name = "getResolvedSession")]
pub fn get_resolved_session(state: String) -> napi::Result<String> {
    run(move || {
        let state = js_bridge::js::from_json(&state)?;
        let out = port::get_resolved_session(state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `validateOAuthEndpoint`.
#[napi(js_name = "validateOAuthEndpoint")]
pub fn validate_o_auth_endpoint(raw_url: String, field: String) -> napi::Result<String> {
    run(move || {
        let raw_url = js_bridge::js::from_json(&raw_url)?;
        let field = js_bridge::js::from_json(&field)?;
        let out = port::validate_o_auth_endpoint(raw_url, field)?;
        js_bridge::js::to_json(&out)
    })
}

/// `discoverEndpoints`.
#[napi(js_name = "discoverEndpoints")]
pub async fn discover_endpoints() -> napi::Result<String> {
    run_async(async move {
        let out = port::discover_endpoints().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `decodeIdTokenEmail`.
#[napi(js_name = "decodeIdTokenEmail")]
pub fn decode_id_token_email(id_token: String) -> napi::Result<String> {
    run(move || {
        let id_token = js_bridge::js::from_json(&id_token)?;
        let out = port::decode_id_token_email(id_token)?;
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

static S_BUILD_KIMCHI_AUTH_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_KIMCHI_AUTH_URL_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_KIMCHI_AUTH_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildKimchiAuthUrl` over the binary wire.
#[napi(js_name = "buildKimchiAuthUrlWire")]
pub fn build_kimchi_auth_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let callback_url: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_KIMCHI_AUTH_URL_0)?;
        let state: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_KIMCHI_AUTH_URL_1)?;
        let out = &port::build_kimchi_auth_url(callback_url, state)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_KIMCHI_AUTH_URL_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_O_AUTH_ENDPOINT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_VALIDATE_O_AUTH_ENDPOINT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_VALIDATE_O_AUTH_ENDPOINT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `validateOAuthEndpoint` over the binary wire.
#[napi(js_name = "validateOAuthEndpointWire")]
pub fn validate_o_auth_endpoint_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_url: serde_json::Value = js_bridge::wire::read_value(r, &S_VALIDATE_O_AUTH_ENDPOINT_0)?;
        let field: serde_json::Value = js_bridge::wire::read_value(r, &S_VALIDATE_O_AUTH_ENDPOINT_1)?;
        let out = &port::validate_o_auth_endpoint(raw_url, field)?;
        js_bridge::wire::write_value(w, out, &S_VALIDATE_O_AUTH_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_DECODE_ID_TOKEN_EMAIL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_ID_TOKEN_EMAIL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeIdTokenEmail` over the binary wire.
#[napi(js_name = "decodeIdTokenEmailWire")]
pub fn decode_id_token_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id_token: serde_json::Value = js_bridge::wire::read_value(r, &S_DECODE_ID_TOKEN_EMAIL_0)?;
        let out = &port::decode_id_token_email(id_token)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_ID_TOKEN_EMAIL_OUT)?;
        Ok(())
    })
}
