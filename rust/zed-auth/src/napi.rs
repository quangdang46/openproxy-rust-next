//! JS bindings for `open-sse/shared/zedAuth.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `encodeZedPrivateKeyVerifier`.
#[napi(js_name = "encodeZedPrivateKeyVerifier")]
pub fn encode_zed_private_key_verifier(private_key_pem: String) -> napi::Result<String> {
    run(move || {
        let private_key_pem = js_bridge::js::from_json(&private_key_pem)?;
        let out = port::encode_zed_private_key_verifier(private_key_pem)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeZedPrivateKeyVerifier`.
#[napi(js_name = "decodeZedPrivateKeyVerifier")]
pub fn decode_zed_private_key_verifier(verifier: String) -> napi::Result<String> {
    run(move || {
        let verifier = js_bridge::js::from_json(&verifier)?;
        let out = port::decode_zed_private_key_verifier(verifier)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseZedCallbackPayload`.
#[napi(js_name = "parseZedCallbackPayload")]
pub fn parse_zed_callback_payload(input: String) -> napi::Result<String> {
    run(move || {
        let input = js_bridge::js::from_json(&input)?;
        let out = port::parse_zed_callback_payload(input)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildZedUserAuthHeader`.
#[napi(js_name = "buildZedUserAuthHeader")]
pub fn build_zed_user_auth_header(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = port::build_zed_user_auth_header(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveZedOrganizationId`.
#[napi(js_name = "resolveZedOrganizationId")]
pub fn resolve_zed_organization_id(credentials: String, user_info: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let user_info = js_bridge::js::from_json(&user_info)?;
        let out = port::resolve_zed_organization_id(credentials, user_info)?;
        js_bridge::js::to_json(&out)
    })
}

/// `mapZedModel`.
#[napi(js_name = "mapZedModel")]
pub fn map_zed_model(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::map_zed_model(model)?;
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

static S_ENCODE_ZED_PRIVATE_KEY_VERIFIER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENCODE_ZED_PRIVATE_KEY_VERIFIER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `encodeZedPrivateKeyVerifier` over the binary wire.
#[napi(js_name = "encodeZedPrivateKeyVerifierWire")]
pub fn encode_zed_private_key_verifier_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let private_key_pem: Value = js_bridge::wire::read_value(r, &S_ENCODE_ZED_PRIVATE_KEY_VERIFIER_0)?;
        let out = &port::encode_zed_private_key_verifier(private_key_pem)?;
        js_bridge::wire::write_value(w, out, &S_ENCODE_ZED_PRIVATE_KEY_VERIFIER_OUT)?;
        Ok(())
    })
}

static S_DECODE_ZED_PRIVATE_KEY_VERIFIER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_ZED_PRIVATE_KEY_VERIFIER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeZedPrivateKeyVerifier` over the binary wire.
#[napi(js_name = "decodeZedPrivateKeyVerifierWire")]
pub fn decode_zed_private_key_verifier_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let verifier: Value = js_bridge::wire::read_value(r, &S_DECODE_ZED_PRIVATE_KEY_VERIFIER_0)?;
        let out = &port::decode_zed_private_key_verifier(verifier)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_ZED_PRIVATE_KEY_VERIFIER_OUT)?;
        Ok(())
    })
}

static S_PARSE_ZED_CALLBACK_PAYLOAD_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_ZED_CALLBACK_PAYLOAD_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseZedCallbackPayload` over the binary wire.
#[napi(js_name = "parseZedCallbackPayloadWire")]
pub fn parse_zed_callback_payload_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: Value = js_bridge::wire::read_value(r, &S_PARSE_ZED_CALLBACK_PAYLOAD_0)?;
        let out = &port::parse_zed_callback_payload(input)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_ZED_CALLBACK_PAYLOAD_OUT)?;
        Ok(())
    })
}

static S_BUILD_ZED_USER_AUTH_HEADER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_ZED_USER_AUTH_HEADER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildZedUserAuthHeader` over the binary wire.
#[napi(js_name = "buildZedUserAuthHeaderWire")]
pub fn build_zed_user_auth_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: Value = js_bridge::wire::read_value(r, &S_BUILD_ZED_USER_AUTH_HEADER_0)?;
        let out = &port::build_zed_user_auth_header(credentials)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_ZED_USER_AUTH_HEADER_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_ZED_ORGANIZATION_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_ZED_ORGANIZATION_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveZedOrganizationId` over the binary wire.
#[napi(js_name = "resolveZedOrganizationIdWire")]
pub fn resolve_zed_organization_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: Value = js_bridge::wire::read_value(r, &S_RESOLVE_ZED_ORGANIZATION_ID_0)?;
        let user_info: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::resolve_zed_organization_id(credentials, user_info)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_ZED_ORGANIZATION_ID_OUT)?;
        Ok(())
    })
}

static S_MAP_ZED_MODEL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MAP_ZED_MODEL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `mapZedModel` over the binary wire.
#[napi(js_name = "mapZedModelWire")]
pub fn map_zed_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: Value = js_bridge::wire::read_value(r, &S_MAP_ZED_MODEL_0)?;
        let out = &port::map_zed_model(model)?;
        js_bridge::wire::write_value(w, out, &S_MAP_ZED_MODEL_OUT)?;
        Ok(())
    })
}
