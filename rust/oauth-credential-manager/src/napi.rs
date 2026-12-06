//! JS bindings for `open-sse/services/oauthCredentialManager.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
mod num;
mod time;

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

/// `getCredentialExpiryMs`.
#[napi(js_name = "getCredentialExpiryMs")]
pub fn get_credential_expiry_ms(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = port::get_credential_expiry_ms(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getCredentialLastRefreshMs`.
#[napi(js_name = "getCredentialLastRefreshMs")]
pub fn get_credential_last_refresh_ms(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = port::get_credential_last_refresh_ms(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isCodexRefreshStale`.
#[napi(js_name = "isCodexRefreshStale")]
pub fn is_codex_refresh_stale(
    credentials: String,
    now_ms: String,
    max_age_ms: String,
) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let now_ms = js_bridge::js::from_json(&now_ms)?;
        let max_age_ms = js_bridge::js::from_json(&max_age_ms)?;
        let out = port::is_codex_refresh_stale(credentials, now_ms, max_age_ms)?;
        js_bridge::js::to_json(&out)
    })
}

/// `shouldRefreshCredentials`.
#[napi(js_name = "shouldRefreshCredentials")]
pub fn should_refresh_credentials(
    provider: String,
    credentials: String,
    now_ms: String,
) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let now_ms = js_bridge::js::from_json(&now_ms)?;
        let out = port::should_refresh_credentials(provider, credentials, now_ms)?;
        js_bridge::js::to_json(&out)
    })
}

/// `mergeProviderSpecificData`.
#[napi(js_name = "mergeProviderSpecificData")]
pub fn merge_provider_specific_data(existing: String, next: String) -> napi::Result<String> {
    run(move || {
        let existing = js_bridge::js::from_json(&existing)?;
        let next = js_bridge::js::from_json(&next)?;
        let out = port::merge_provider_specific_data(existing, next)?;
        js_bridge::js::to_json(&out)
    })
}

/// `mergeRefreshedCredentials`.
#[napi(js_name = "mergeRefreshedCredentials")]
pub fn merge_refreshed_credentials(
    provider: String,
    current_credentials: String,
    refreshed_credentials: String,
    now_ms: String,
) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let current_credentials = js_bridge::js::from_json(&current_credentials)?;
        let refreshed_credentials = js_bridge::js::from_json(&refreshed_credentials)?;
        let now_ms = js_bridge::js::from_json(&now_ms)?;
        let out = port::merge_refreshed_credentials(
            provider,
            current_credentials,
            refreshed_credentials,
            now_ms,
        )?;
        js_bridge::js::to_json(&out)
    })
}

// `withCredentialRefreshLock` and `refreshProviderCredentials` are js_only
// (module-level lock Map + JS callback / network refresh) — no bindings.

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

static S_GET_CREDENTIAL_EXPIRY_MS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_CREDENTIAL_EXPIRY_MS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getCredentialExpiryMs` over the binary wire.
#[napi(js_name = "getCredentialExpiryMsWire")]
pub fn get_credential_expiry_ms_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_CREDENTIAL_EXPIRY_MS_0)?;
        let out = &port::get_credential_expiry_ms(credentials)?;
        js_bridge::wire::write_value(w, out, &S_GET_CREDENTIAL_EXPIRY_MS_OUT)?;
        Ok(())
    })
}

static S_GET_CREDENTIAL_LAST_REFRESH_MS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_CREDENTIAL_LAST_REFRESH_MS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getCredentialLastRefreshMs` over the binary wire.
#[napi(js_name = "getCredentialLastRefreshMsWire")]
pub fn get_credential_last_refresh_ms_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value =
            js_bridge::wire::read_value(r, &S_GET_CREDENTIAL_LAST_REFRESH_MS_0)?;
        let out = &port::get_credential_last_refresh_ms(credentials)?;
        js_bridge::wire::write_value(w, out, &S_GET_CREDENTIAL_LAST_REFRESH_MS_OUT)?;
        Ok(())
    })
}

static S_IS_CODEX_REFRESH_STALE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_CODEX_REFRESH_STALE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isCodexRefreshStale` over the binary wire.
#[napi(js_name = "isCodexRefreshStaleWire")]
pub fn is_codex_refresh_stale_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_CODEX_REFRESH_STALE_0)?;
        let now_ms: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let max_age_ms: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::is_codex_refresh_stale(credentials, now_ms, max_age_ms)?;
        js_bridge::wire::write_value(w, out, &S_IS_CODEX_REFRESH_STALE_OUT)?;
        Ok(())
    })
}

static S_SHOULD_REFRESH_CREDENTIALS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SHOULD_REFRESH_CREDENTIALS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SHOULD_REFRESH_CREDENTIALS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `shouldRefreshCredentials` over the binary wire.
#[napi(js_name = "shouldRefreshCredentialsWire")]
pub fn should_refresh_credentials_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value = js_bridge::wire::read_value(r, &S_SHOULD_REFRESH_CREDENTIALS_0)?;
        let credentials: serde_json::Value = js_bridge::wire::read_value(r, &S_SHOULD_REFRESH_CREDENTIALS_1)?;
        let now_ms: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::should_refresh_credentials(provider, credentials, now_ms)?;
        js_bridge::wire::write_value(w, out, &S_SHOULD_REFRESH_CREDENTIALS_OUT)?;
        Ok(())
    })
}

static S_MERGE_PROVIDER_SPECIFIC_DATA_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MERGE_PROVIDER_SPECIFIC_DATA_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MERGE_PROVIDER_SPECIFIC_DATA_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `mergeProviderSpecificData` over the binary wire.
#[napi(js_name = "mergeProviderSpecificDataWire")]
pub fn merge_provider_specific_data_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let existing: serde_json::Value = js_bridge::wire::read_value(r, &S_MERGE_PROVIDER_SPECIFIC_DATA_0)?;
        let next: serde_json::Value = js_bridge::wire::read_value(r, &S_MERGE_PROVIDER_SPECIFIC_DATA_1)?;
        let out = &port::merge_provider_specific_data(existing, next)?;
        js_bridge::wire::write_value(w, out, &S_MERGE_PROVIDER_SPECIFIC_DATA_OUT)?;
        Ok(())
    })
}

static S_MERGE_REFRESHED_CREDENTIALS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MERGE_REFRESHED_CREDENTIALS_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MERGE_REFRESHED_CREDENTIALS_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_MERGE_REFRESHED_CREDENTIALS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `mergeRefreshedCredentials` over the binary wire.
#[napi(js_name = "mergeRefreshedCredentialsWire")]
pub fn merge_refreshed_credentials_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value = js_bridge::wire::read_value(r, &S_MERGE_REFRESHED_CREDENTIALS_0)?;
        let current_credentials: serde_json::Value =
            js_bridge::wire::read_value(r, &S_MERGE_REFRESHED_CREDENTIALS_1)?;
        let refreshed_credentials: serde_json::Value =
            js_bridge::wire::read_value(r, &S_MERGE_REFRESHED_CREDENTIALS_2)?;
        let now_ms: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::merge_refreshed_credentials(
            provider,
            current_credentials,
            refreshed_credentials,
            now_ms,
        )?;
        js_bridge::wire::write_value(w, out, &S_MERGE_REFRESHED_CREDENTIALS_OUT)?;
        Ok(())
    })
}
