//! NAPI bindings for `src/lib/oauth/providerHelpers.js`, preserved
//! verbatim from the rust-anything scaffold for the `napi-compat`
//! transition feature. Regenerate-era code — do not extend; scheduled for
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

/// `extractCodexAccountInfo`.
#[napi(js_name = "extractCodexAccountInfo")]
pub fn extract_codex_account_info(id_token: String) -> napi::Result<String> {
    run(move || {
        let id_token = js_bridge::js::from_json(&id_token)?;
        let out = port::extract_codex_account_info(id_token)?;
        js_bridge::js::to_json(&out)
    })
}

/// `validateXaiOAuthEndpoint`.
#[napi(js_name = "validateXaiOAuthEndpoint")]
pub fn validate_xai_o_auth_endpoint(raw_url: String, field: String) -> napi::Result<String> {
    run(move || {
        let raw_url = js_bridge::js::from_json(&raw_url)?;
        let field = js_bridge::js::from_json(&field)?;
        let out = port::validate_xai_o_auth_endpoint(raw_url, field)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeXaiIdTokenEmail`.
#[napi(js_name = "decodeXaiIdTokenEmail")]
pub fn decode_xai_id_token_email(id_token: String) -> napi::Result<String> {
    run(move || {
        let id_token = js_bridge::js::from_json(&id_token)?;
        let out = port::decode_xai_id_token_email(id_token)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeJwtPayload`.
#[napi(js_name = "decodeJwtPayload")]
pub fn decode_jwt_payload(jwt: String) -> napi::Result<String> {
    run(move || {
        let jwt = js_bridge::js::from_json(&jwt)?;
        let out = port::decode_jwt_payload(jwt)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractEmailFromAccessToken`.
#[napi(js_name = "extractEmailFromAccessToken")]
pub fn extract_email_from_access_token(access_token: String) -> napi::Result<String> {
    run(move || {
        let access_token = js_bridge::js::from_json(&access_token)?;
        let out = port::extract_email_from_access_token(access_token)?;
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

static S_EXTRACT_CODEX_ACCOUNT_INFO_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_CODEX_ACCOUNT_INFO_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractCodexAccountInfo` over the binary wire.
#[napi(js_name = "extractCodexAccountInfoWire")]
pub fn extract_codex_account_info_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id_token: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_CODEX_ACCOUNT_INFO_0)?;
        let out = &port::extract_codex_account_info(id_token)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_CODEX_ACCOUNT_INFO_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_XAI_O_AUTH_ENDPOINT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_VALIDATE_XAI_O_AUTH_ENDPOINT_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_VALIDATE_XAI_O_AUTH_ENDPOINT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `validateXaiOAuthEndpoint` over the binary wire.
#[napi(js_name = "validateXaiOAuthEndpointWire")]
pub fn validate_xai_o_auth_endpoint_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_url: serde_json::Value = js_bridge::wire::read_value(r, &S_VALIDATE_XAI_O_AUTH_ENDPOINT_0)?;
        let field: serde_json::Value = js_bridge::wire::read_value(r, &S_VALIDATE_XAI_O_AUTH_ENDPOINT_1)?;
        let out = &port::validate_xai_o_auth_endpoint(raw_url, field)?;
        js_bridge::wire::write_value(w, out, &S_VALIDATE_XAI_O_AUTH_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_DECODE_XAI_ID_TOKEN_EMAIL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_XAI_ID_TOKEN_EMAIL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeXaiIdTokenEmail` over the binary wire.
#[napi(js_name = "decodeXaiIdTokenEmailWire")]
pub fn decode_xai_id_token_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id_token: serde_json::Value = js_bridge::wire::read_value(r, &S_DECODE_XAI_ID_TOKEN_EMAIL_0)?;
        let out = &port::decode_xai_id_token_email(id_token)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_XAI_ID_TOKEN_EMAIL_OUT)?;
        Ok(())
    })
}

static S_DECODE_JWT_PAYLOAD_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_JWT_PAYLOAD_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeJwtPayload` over the binary wire.
#[napi(js_name = "decodeJwtPayloadWire")]
pub fn decode_jwt_payload_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let jwt: serde_json::Value = js_bridge::wire::read_value(r, &S_DECODE_JWT_PAYLOAD_0)?;
        let out = &port::decode_jwt_payload(jwt)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_JWT_PAYLOAD_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_EMAIL_FROM_ACCESS_TOKEN_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_EMAIL_FROM_ACCESS_TOKEN_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractEmailFromAccessToken` over the binary wire.
#[napi(js_name = "extractEmailFromAccessTokenWire")]
pub fn extract_email_from_access_token_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let access_token: serde_json::Value =
            js_bridge::wire::read_value(r, &S_EXTRACT_EMAIL_FROM_ACCESS_TOKEN_0)?;
        let out = &port::extract_email_from_access_token(access_token)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_EMAIL_FROM_ACCESS_TOKEN_OUT)?;
        Ok(())
    })
}
