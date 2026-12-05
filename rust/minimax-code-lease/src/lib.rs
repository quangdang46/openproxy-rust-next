//! JS bindings for `open-sse/services/minimaxCodeLease.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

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

/// `isLeaseConnection`.
#[napi(js_name = "isLeaseConnection")]
pub fn is_lease_connection(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = crate::js::from_json(&credentials)?;
        let out = port::is_lease_connection(credentials)?;
        crate::js::to_json(&out)
    })
}

/// `resolveMcodeDataDir`.
#[napi(js_name = "resolveMcodeDataDir")]
pub fn resolve_mcode_data_dir(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = crate::js::from_json(&credentials)?;
        let out = port::resolve_mcode_data_dir(credentials)?;
        crate::js::to_json(&out)
    })
}

/// `resolveLeaseEndpoint`.
#[napi(js_name = "resolveLeaseEndpoint")]
pub fn resolve_lease_endpoint(data_dir: String, platform: String) -> napi::Result<String> {
    run(move || {
        let data_dir = crate::js::from_json(&data_dir)?;
        let platform = crate::js::from_json(&platform)?;
        let out = port::resolve_lease_endpoint(data_dir, platform)?;
        crate::js::to_json(&out)
    })
}

/// `readCapability`.
#[napi(js_name = "readCapability")]
pub fn read_capability(data_dir: String) -> napi::Result<String> {
    run(move || {
        let data_dir = crate::js::from_json(&data_dir)?;
        let out = port::read_capability(data_dir)?;
        crate::js::to_json(&out)
    })
}

/// `encodeFrame`.
#[napi(js_name = "encodeFrame")]
pub fn encode_frame(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::encode_frame(value)?;
        crate::js::to_json(&out)
    })
}

/// `requestStatus`.
#[napi(js_name = "requestStatus")]
pub async fn request_status(data_dir: String, timeout_ms: Option<f64>) -> napi::Result<String> {
    run_async(async move {
        let data_dir = crate::js::from_json(&data_dir)?;
        let out = port::request_status(data_dir, timeout_ms).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `requestLease`.
#[napi(js_name = "requestLease")]
pub async fn request_lease(
    data_dir: String,
    min_validity_ms: String,
    timeout_ms: Option<f64>,
) -> napi::Result<String> {
    run_async(async move {
        let data_dir = crate::js::from_json(&data_dir)?;
        let min_validity_ms = crate::js::from_json(&min_validity_ms)?;
        let out = port::request_lease(data_dir, min_validity_ms, timeout_ms).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `createTokenManager`.
#[napi(js_name = "createTokenManager")]
pub fn create_token_manager(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::create_token_manager(arg0)?;
        crate::js::to_json(&out)
    })
}

/// `getLeaseManager`.
#[napi(js_name = "getLeaseManager")]
pub fn get_lease_manager(data_dir: String, log: String) -> napi::Result<String> {
    run(move || {
        let data_dir = crate::js::from_json(&data_dir)?;
        let log = crate::js::from_json(&log)?;
        let out = port::get_lease_manager(data_dir, log)?;
        crate::js::to_json(&out)
    })
}

/// `getLeaseToken`.
#[napi(js_name = "getLeaseToken")]
pub async fn get_lease_token(credentials: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let credentials = crate::js::from_json(&credentials)?;
        let log = crate::js::from_json(&log)?;
        let out = port::get_lease_token(credentials, log).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `invalidateLeaseToken`.
#[napi(js_name = "invalidateLeaseToken")]
pub fn invalidate_lease_token(
    credentials: String,
    reason: String,
    log: String,
) -> napi::Result<String> {
    run(move || {
        let credentials = crate::js::from_json(&credentials)?;
        let reason = crate::js::from_json(&reason)?;
        let log = crate::js::from_json(&log)?;
        let out = port::invalidate_lease_token(credentials, reason, log)?;
        crate::js::to_json(&out)
    })
}

/// Class `FrameDecoder`.
#[napi(js_name = "FrameDecoder")]
pub struct FrameDecoder {
    inner: port::FrameDecoder,
}

#[napi]
impl FrameDecoder {
    #[napi(constructor)]
    pub fn new() -> napi::Result<Self> {
        run(move || {
            let out = port::FrameDecoder::new()?;
            Ok(Self { inner: out })
        })
    }

    #[napi(js_name = "push")]
    pub fn push(&mut self, chunk: String) -> napi::Result<String> {
        let inner = &mut self.inner;
        run(move || {
            let chunk = crate::js::from_json(&chunk)?;
            let out = inner.push(chunk)?;
            crate::js::to_json(&out)
        })
    }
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
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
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

static S_IS_LEASE_CONNECTION_0: wire::Schema = wire::Schema::Dyn;
static S_IS_LEASE_CONNECTION_OUT: wire::Schema = wire::Schema::Dyn;

/// `isLeaseConnection` over the binary wire.
#[napi(js_name = "isLeaseConnectionWire")]
pub fn is_lease_connection_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = wire::read_value(r, &S_IS_LEASE_CONNECTION_0)?;
        let out = &port::is_lease_connection(credentials)?;
        wire::write_value(w, out, &S_IS_LEASE_CONNECTION_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_MCODE_DATA_DIR_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_MCODE_DATA_DIR_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveMcodeDataDir` over the binary wire.
#[napi(js_name = "resolveMcodeDataDirWire")]
pub fn resolve_mcode_data_dir_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = wire::read_value(r, &S_RESOLVE_MCODE_DATA_DIR_0)?;
        let out = &port::resolve_mcode_data_dir(credentials)?;
        wire::write_value(w, out, &S_RESOLVE_MCODE_DATA_DIR_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_LEASE_ENDPOINT_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_LEASE_ENDPOINT_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveLeaseEndpoint` over the binary wire.
#[napi(js_name = "resolveLeaseEndpointWire")]
pub fn resolve_lease_endpoint_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data_dir: serde_json::Value = wire::read_value(r, &S_RESOLVE_LEASE_ENDPOINT_0)?;
        let platform: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::resolve_lease_endpoint(data_dir, platform)?;
        wire::write_value(w, out, &S_RESOLVE_LEASE_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_READ_CAPABILITY_0: wire::Schema = wire::Schema::Dyn;
static S_READ_CAPABILITY_OUT: wire::Schema = wire::Schema::Dyn;

/// `readCapability` over the binary wire.
#[napi(js_name = "readCapabilityWire")]
pub fn read_capability_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data_dir: serde_json::Value = wire::read_value(r, &S_READ_CAPABILITY_0)?;
        let out = &port::read_capability(data_dir)?;
        wire::write_value(w, out, &S_READ_CAPABILITY_OUT)?;
        Ok(())
    })
}

static S_ENCODE_FRAME_0: wire::Schema = wire::Schema::Dyn;
static S_ENCODE_FRAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `encodeFrame` over the binary wire.
#[napi(js_name = "encodeFrameWire")]
pub fn encode_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_ENCODE_FRAME_0)?;
        let out = &port::encode_frame(value)?;
        wire::write_value(w, out, &S_ENCODE_FRAME_OUT)?;
        Ok(())
    })
}

static S_CREATE_TOKEN_MANAGER_OUT: wire::Schema = wire::Schema::Dyn;

/// `createTokenManager` over the binary wire.
#[napi(js_name = "createTokenManagerWire")]
pub fn create_token_manager_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::create_token_manager(arg0)?;
        wire::write_value(w, out, &S_CREATE_TOKEN_MANAGER_OUT)?;
        Ok(())
    })
}

static S_GET_LEASE_MANAGER_0: wire::Schema = wire::Schema::Dyn;
static S_GET_LEASE_MANAGER_1: wire::Schema = wire::Schema::Dyn;
static S_GET_LEASE_MANAGER_OUT: wire::Schema = wire::Schema::Dyn;

/// `getLeaseManager` over the binary wire.
#[napi(js_name = "getLeaseManagerWire")]
pub fn get_lease_manager_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data_dir: serde_json::Value = wire::read_value(r, &S_GET_LEASE_MANAGER_0)?;
        let log: serde_json::Value = wire::read_value(r, &S_GET_LEASE_MANAGER_1)?;
        let out = &port::get_lease_manager(data_dir, log)?;
        wire::write_value(w, out, &S_GET_LEASE_MANAGER_OUT)?;
        Ok(())
    })
}

static S_INVALIDATE_LEASE_TOKEN_0: wire::Schema = wire::Schema::Dyn;
static S_INVALIDATE_LEASE_TOKEN_1: wire::Schema = wire::Schema::Dyn;
static S_INVALIDATE_LEASE_TOKEN_2: wire::Schema = wire::Schema::Dyn;
static S_INVALIDATE_LEASE_TOKEN_OUT: wire::Schema = wire::Schema::Dyn;

/// `invalidateLeaseToken` over the binary wire.
#[napi(js_name = "invalidateLeaseTokenWire")]
pub fn invalidate_lease_token_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = wire::read_value(r, &S_INVALIDATE_LEASE_TOKEN_0)?;
        let reason: serde_json::Value = wire::read_value(r, &S_INVALIDATE_LEASE_TOKEN_1)?;
        let log: serde_json::Value = wire::read_value(r, &S_INVALIDATE_LEASE_TOKEN_2)?;
        let out = &port::invalidate_lease_token(credentials, reason, log)?;
        wire::write_value(w, out, &S_INVALIDATE_LEASE_TOKEN_OUT)?;
        Ok(())
    })
}
