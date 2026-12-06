//! NAPI bindings for `open-sse/shared/qoder/constants.js`, preserved verbatim
//! from the rust-anything scaffold for the `napi-compat` transition
//! feature. Regenerate-era code — do not extend; scheduled for deletion
//! with the feature (see `Cargo.toml`).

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

/// `qoderRegionBases`.
#[napi(js_name = "qoderRegionBases")]
pub fn qoder_region_bases(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_region_bases(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderRegionOf`.
#[napi(js_name = "qoderRegionOf")]
pub fn qoder_region_of(provider_id: String) -> napi::Result<String> {
    run(move || {
        let provider_id = js_bridge::js::from_json(&provider_id)?;
        let out = port::qoder_region_of(provider_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderOpenApiBase`.
#[napi(js_name = "qoderOpenApiBase")]
pub fn qoder_open_api_base(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_open_api_base(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderDeviceTokenUrl`.
#[napi(js_name = "qoderDeviceTokenUrl")]
pub fn qoder_device_token_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_device_token_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderUserInfoUrl`.
#[napi(js_name = "qoderUserInfoUrl")]
pub fn qoder_user_info_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_user_info_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderQuotaUsageUrl`.
#[napi(js_name = "qoderQuotaUsageUrl")]
pub fn qoder_quota_usage_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_quota_usage_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderRefreshTokenUrl`.
#[napi(js_name = "qoderRefreshTokenUrl")]
pub fn qoder_refresh_token_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_refresh_token_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderLoginUrl`.
#[napi(js_name = "qoderLoginUrl")]
pub fn qoder_login_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_login_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderWebsiteUrl`.
#[napi(js_name = "qoderWebsiteUrl")]
pub fn qoder_website_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_website_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderJobTokenExchangeUrl`.
#[napi(js_name = "qoderJobTokenExchangeUrl")]
pub fn qoder_job_token_exchange_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_job_token_exchange_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderModelListUrl`.
#[napi(js_name = "qoderModelListUrl")]
pub fn qoder_model_list_url(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_model_list_url(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `qoderInferenceBase`.
#[napi(js_name = "qoderInferenceBase")]
pub fn qoder_inference_base(credentials: String, region: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let region = js_bridge::js::from_json(&region)?;
        let out = port::qoder_inference_base(credentials, region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getQoderStaticModelConfig`.
#[napi(js_name = "getQoderStaticModelConfig")]
pub fn get_qoder_static_model_config(key: String) -> napi::Result<String> {
    run(move || {
        let key = js_bridge::js::from_json(&key)?;
        let out = port::get_qoder_static_model_config(key)?;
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

static S_QODER_REGION_BASES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_REGION_BASES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderRegionBases` over the binary wire.
#[napi(js_name = "qoderRegionBasesWire")]
pub fn qoder_region_bases_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_REGION_BASES_0)?;
        let out = &port::qoder_region_bases(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_REGION_BASES_OUT)?;
        Ok(())
    })
}

static S_QODER_REGION_OF_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_REGION_OF_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderRegionOf` over the binary wire.
#[napi(js_name = "qoderRegionOfWire")]
pub fn qoder_region_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider_id: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_REGION_OF_0)?;
        let out = &port::qoder_region_of(provider_id)?;
        js_bridge::wire::write_value(w, out, &S_QODER_REGION_OF_OUT)?;
        Ok(())
    })
}

static S_QODER_OPEN_API_BASE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_OPEN_API_BASE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderOpenApiBase` over the binary wire.
#[napi(js_name = "qoderOpenApiBaseWire")]
pub fn qoder_open_api_base_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_OPEN_API_BASE_0)?;
        let out = &port::qoder_open_api_base(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_OPEN_API_BASE_OUT)?;
        Ok(())
    })
}

static S_QODER_DEVICE_TOKEN_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_DEVICE_TOKEN_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderDeviceTokenUrl` over the binary wire.
#[napi(js_name = "qoderDeviceTokenUrlWire")]
pub fn qoder_device_token_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_DEVICE_TOKEN_URL_0)?;
        let out = &port::qoder_device_token_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_DEVICE_TOKEN_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_USER_INFO_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_USER_INFO_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderUserInfoUrl` over the binary wire.
#[napi(js_name = "qoderUserInfoUrlWire")]
pub fn qoder_user_info_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_USER_INFO_URL_0)?;
        let out = &port::qoder_user_info_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_USER_INFO_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_QUOTA_USAGE_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_QUOTA_USAGE_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderQuotaUsageUrl` over the binary wire.
#[napi(js_name = "qoderQuotaUsageUrlWire")]
pub fn qoder_quota_usage_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_QUOTA_USAGE_URL_0)?;
        let out = &port::qoder_quota_usage_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_QUOTA_USAGE_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_REFRESH_TOKEN_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_REFRESH_TOKEN_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderRefreshTokenUrl` over the binary wire.
#[napi(js_name = "qoderRefreshTokenUrlWire")]
pub fn qoder_refresh_token_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_REFRESH_TOKEN_URL_0)?;
        let out = &port::qoder_refresh_token_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_REFRESH_TOKEN_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_LOGIN_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_LOGIN_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderLoginUrl` over the binary wire.
#[napi(js_name = "qoderLoginUrlWire")]
pub fn qoder_login_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_LOGIN_URL_0)?;
        let out = &port::qoder_login_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_LOGIN_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_WEBSITE_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_WEBSITE_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderWebsiteUrl` over the binary wire.
#[napi(js_name = "qoderWebsiteUrlWire")]
pub fn qoder_website_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_WEBSITE_URL_0)?;
        let out = &port::qoder_website_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_WEBSITE_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_JOB_TOKEN_EXCHANGE_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_JOB_TOKEN_EXCHANGE_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderJobTokenExchangeUrl` over the binary wire.
#[napi(js_name = "qoderJobTokenExchangeUrlWire")]
pub fn qoder_job_token_exchange_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_JOB_TOKEN_EXCHANGE_URL_0)?;
        let out = &port::qoder_job_token_exchange_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_JOB_TOKEN_EXCHANGE_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_MODEL_LIST_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_MODEL_LIST_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderModelListUrl` over the binary wire.
#[napi(js_name = "qoderModelListUrlWire")]
pub fn qoder_model_list_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_MODEL_LIST_URL_0)?;
        let out = &port::qoder_model_list_url(region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_MODEL_LIST_URL_OUT)?;
        Ok(())
    })
}

static S_QODER_INFERENCE_BASE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_QODER_INFERENCE_BASE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `qoderInferenceBase` over the binary wire.
#[napi(js_name = "qoderInferenceBaseWire")]
pub fn qoder_inference_base_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = js_bridge::wire::read_value(r, &S_QODER_INFERENCE_BASE_0)?;
        let region: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::qoder_inference_base(credentials, region)?;
        js_bridge::wire::write_value(w, out, &S_QODER_INFERENCE_BASE_OUT)?;
        Ok(())
    })
}

static S_GET_QODER_STATIC_MODEL_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_QODER_STATIC_MODEL_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getQoderStaticModelConfig` over the binary wire.
#[napi(js_name = "getQoderStaticModelConfigWire")]
pub fn get_qoder_static_model_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let key: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_QODER_STATIC_MODEL_CONFIG_0)?;
        let out = &port::get_qoder_static_model_config(key)?;
        js_bridge::wire::write_value(w, out, &S_GET_QODER_STATIC_MODEL_CONFIG_OUT)?;
        Ok(())
    })
}
