//! NAPI bridge for `src/lib/` — transition-only, compiled under the
//! `napi-compat` feature. Kept verbatim from the scaffold lib.rs so
//! `index.cjs` keeps working during the JS→Rust transition.

use napi_derive::napi;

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

/// `isValidComboPresetName`.
#[napi(js_name = "isValidComboPresetName")]
pub fn is_valid_combo_preset_name(name: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::is_valid_combo_preset_name(name)?;
        Ok(out)
    })
}

/// `isXaiModel`.
#[napi(js_name = "isXaiModel")]
pub fn is_xai_model(model_id: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::is_xai_model(model_id)?;
        Ok(out)
    })
}

/// `normalizeProviderSpecificData`.
#[napi(js_name = "normalizeProviderSpecificData")]
pub fn normalize_provider_specific_data(
    provider: String,
    body: String,
    provider_specific_data: String,
) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let body = js_bridge::js::from_json(&body)?;
        let provider_specific_data = js_bridge::js::from_json(&provider_specific_data)?;
        let out = crate::port::normalize_provider_specific_data(provider, body, provider_specific_data)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseGrokBuildConfig`.
#[napi(js_name = "parseGrokBuildConfig")]
pub fn parse_grok_build_config(toml: String) -> napi::Result<String> {
    run(move || {
        let toml = js_bridge::js::from_json(&toml)?;
        let out = crate::port::parse_grok_build_config(toml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `applyGrokBuildConfig`.
#[napi(js_name = "applyGrokBuildConfig")]
pub fn apply_grok_build_config(toml: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let toml = js_bridge::js::from_json(&toml)?;
        let arg1 = js_bridge::js::from_json(&arg1)?;
        let out = crate::port::apply_grok_build_config(toml, arg1)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resetGrokBuildConfig`.
#[napi(js_name = "resetGrokBuildConfig")]
pub fn reset_grok_build_config(toml: String) -> napi::Result<String> {
    run(move || {
        let toml = js_bridge::js::from_json(&toml)?;
        let out = crate::port::reset_grok_build_config(toml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getGrokSubagentSlot`.
#[napi(js_name = "getGrokSubagentSlot")]
pub fn get_grok_subagent_slot(r#type: String) -> napi::Result<String> {
    run(move || {
        let r#type = js_bridge::js::from_json(&r#type)?;
        let out = crate::port::get_grok_subagent_slot(r#type)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveMimoRegionBase`.
#[napi(js_name = "resolveMimoRegionBase")]
pub fn resolve_mimo_region_base(region: String) -> napi::Result<String> {
    run(move || {
        let region = js_bridge::js::from_json(&region)?;
        let out = crate::port::resolve_mimo_region_base(region)?;
        js_bridge::js::to_json(&out)
    })
}

/// `originOf`.
#[napi(js_name = "originOf")]
pub fn origin_of(request: String) -> napi::Result<String> {
    run(move || {
        let request = js_bridge::js::from_json(&request)?;
        let out = crate::port::origin_of(request)?;
        js_bridge::js::to_json(&out)
    })
}

/// `clearedSessionCookie`.
#[napi(js_name = "clearedSessionCookie")]
pub fn cleared_session_cookie() -> napi::Result<String> {
    run(move || {
        let out = crate::port::cleared_session_cookie()?;
        js_bridge::js::to_json(&out)
    })
}

/// `encodeSessionCookie`.
#[napi(js_name = "encodeSessionCookie")]
pub fn encode_session_cookie(sess: String) -> napi::Result<String> {
    run(move || {
        let sess = js_bridge::js::from_json(&sess)?;
        let out = crate::port::encode_session_cookie(sess)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeSessionCookie`.
#[napi(js_name = "decodeSessionCookie")]
pub fn decode_session_cookie(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = crate::port::decode_session_cookie(value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `sessionFromRequest`.
#[napi(js_name = "sessionFromRequest")]
pub fn session_from_request(request: String) -> napi::Result<String> {
    run(move || {
        let request = js_bridge::js::from_json(&request)?;
        let out = crate::port::session_from_request(request)?;
        js_bridge::js::to_json(&out)
    })
}

/// `readSessionIdentity`.
#[napi(js_name = "readSessionIdentity")]
pub fn read_session_identity(sess: String) -> napi::Result<String> {
    run(move || {
        let sess = js_bridge::js::from_json(&sess)?;
        let out = crate::port::read_session_identity(sess)?;
        js_bridge::js::to_json(&out)
    })
}

/// `rewriteMimoBases`.
#[napi(js_name = "rewriteMimoBases")]
pub fn rewrite_mimo_bases(
    text: String,
    direction: String,
    origin: String,
    upstream_base: String,
) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let direction = js_bridge::js::from_json(&direction)?;
        let origin = js_bridge::js::from_json(&origin)?;
        let upstream_base = js_bridge::js::from_json(&upstream_base)?;
        let out = crate::port::rewrite_mimo_bases(text, direction, origin, upstream_base)?;
        js_bridge::js::to_json(&out)
    })
}

/// `deRewriteUrl`.
#[napi(js_name = "deRewriteUrl")]
pub fn de_rewrite_url(
    raw_url: String,
    origin: String,
    upstream_base: String,
) -> napi::Result<String> {
    run(move || {
        let raw_url = js_bridge::js::from_json(&raw_url)?;
        let origin = js_bridge::js::from_json(&origin)?;
        let upstream_base = js_bridge::js::from_json(&upstream_base)?;
        let out = crate::port::de_rewrite_url(raw_url, origin, upstream_base)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isAccountProxyPath`.
#[napi(js_name = "isAccountProxyPath")]
pub fn is_account_proxy_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = js_bridge::js::from_json(&pathname)?;
        let out = crate::port::is_account_proxy_path(pathname)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isMimoTakeoverPath`.
#[napi(js_name = "isMimoTakeoverPath")]
pub fn is_mimo_takeover_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = js_bridge::js::from_json(&pathname)?;
        let out = crate::port::is_mimo_takeover_path(pathname)?;
        js_bridge::js::to_json(&out)
    })
}

/// `takeoverUpstreamPath`.
#[napi(js_name = "takeoverUpstreamPath")]
pub fn takeover_upstream_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = js_bridge::js::from_json(&pathname)?;
        let out = crate::port::takeover_upstream_path(pathname)?;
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

/// `isValidComboPresetName` over the binary wire.
#[napi(js_name = "isValidComboPresetNameWire")]
pub fn is_valid_combo_preset_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &crate::port::is_valid_combo_preset_name(name)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isXaiModel` over the binary wire.
#[napi(js_name = "isXaiModelWire")]
pub fn is_xai_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model_id: String = r.string16()?;
        let out = &crate::port::is_xai_model(model_id)?;
        w.bool(*out);
        Ok(())
    })
}

static S_NORMALIZE_PROVIDER_SPECIFIC_DATA_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_PROVIDER_SPECIFIC_DATA_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeProviderSpecificData` over the binary wire.
#[napi(js_name = "normalizeProviderSpecificDataWire")]
pub fn normalize_provider_specific_data_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: Value = js_bridge::wire::read_value(r, &S_NORMALIZE_PROVIDER_SPECIFIC_DATA_0)?;
        let body: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let provider_specific_data: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &crate::port::normalize_provider_specific_data(provider, body, provider_specific_data)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_PROVIDER_SPECIFIC_DATA_OUT)?;
        Ok(())
    })
}

static S_PARSE_GROK_BUILD_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_GROK_BUILD_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseGrokBuildConfig` over the binary wire.
#[napi(js_name = "parseGrokBuildConfigWire")]
pub fn parse_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: Value = js_bridge::wire::read_value(r, &S_PARSE_GROK_BUILD_CONFIG_0)?;
        let out = &crate::port::parse_grok_build_config(toml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_APPLY_GROK_BUILD_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_APPLY_GROK_BUILD_CONFIG_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_APPLY_GROK_BUILD_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `applyGrokBuildConfig` over the binary wire.
#[napi(js_name = "applyGrokBuildConfigWire")]
pub fn apply_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: Value = js_bridge::wire::read_value(r, &S_APPLY_GROK_BUILD_CONFIG_0)?;
        let arg1: Value = js_bridge::wire::read_value(r, &S_APPLY_GROK_BUILD_CONFIG_1)?;
        let out = &crate::port::apply_grok_build_config(toml, arg1)?;
        js_bridge::wire::write_value(w, out, &S_APPLY_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_RESET_GROK_BUILD_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESET_GROK_BUILD_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resetGrokBuildConfig` over the binary wire.
#[napi(js_name = "resetGrokBuildConfigWire")]
pub fn reset_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: Value = js_bridge::wire::read_value(r, &S_RESET_GROK_BUILD_CONFIG_0)?;
        let out = &crate::port::reset_grok_build_config(toml)?;
        js_bridge::wire::write_value(w, out, &S_RESET_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_GET_GROK_SUBAGENT_SLOT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_GROK_SUBAGENT_SLOT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getGrokSubagentSlot` over the binary wire.
#[napi(js_name = "getGrokSubagentSlotWire")]
pub fn get_grok_subagent_slot_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let r#type: Value = js_bridge::wire::read_value(r, &S_GET_GROK_SUBAGENT_SLOT_0)?;
        let out = &crate::port::get_grok_subagent_slot(r#type)?;
        js_bridge::wire::write_value(w, out, &S_GET_GROK_SUBAGENT_SLOT_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_MIMO_REGION_BASE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_MIMO_REGION_BASE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveMimoRegionBase` over the binary wire.
#[napi(js_name = "resolveMimoRegionBaseWire")]
pub fn resolve_mimo_region_base_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: Value = js_bridge::wire::read_value(r, &S_RESOLVE_MIMO_REGION_BASE_0)?;
        let out = &crate::port::resolve_mimo_region_base(region)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_MIMO_REGION_BASE_OUT)?;
        Ok(())
    })
}

static S_ORIGIN_OF_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ORIGIN_OF_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `originOf` over the binary wire.
#[napi(js_name = "originOfWire")]
pub fn origin_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let request: Value = js_bridge::wire::read_value(r, &S_ORIGIN_OF_0)?;
        let out = &crate::port::origin_of(request)?;
        js_bridge::wire::write_value(w, out, &S_ORIGIN_OF_OUT)?;
        Ok(())
    })
}

static S_CLEARED_SESSION_COOKIE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `clearedSessionCookie` over the binary wire.
#[napi(js_name = "clearedSessionCookieWire")]
pub fn cleared_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &crate::port::cleared_session_cookie()?;
        js_bridge::wire::write_value(w, out, &S_CLEARED_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_ENCODE_SESSION_COOKIE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENCODE_SESSION_COOKIE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `encodeSessionCookie` over the binary wire.
#[napi(js_name = "encodeSessionCookieWire")]
pub fn encode_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sess: Value = js_bridge::wire::read_value(r, &S_ENCODE_SESSION_COOKIE_0)?;
        let out = &crate::port::encode_session_cookie(sess)?;
        js_bridge::wire::write_value(w, out, &S_ENCODE_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_DECODE_SESSION_COOKIE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_SESSION_COOKIE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `decodeSessionCookie` over the binary wire.
#[napi(js_name = "decodeSessionCookieWire")]
pub fn decode_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: Value = js_bridge::wire::read_value(r, &S_DECODE_SESSION_COOKIE_0)?;
        let out = &crate::port::decode_session_cookie(value)?;
        js_bridge::wire::write_value(w, out, &S_DECODE_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_SESSION_FROM_REQUEST_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SESSION_FROM_REQUEST_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `sessionFromRequest` over the binary wire.
#[napi(js_name = "sessionFromRequestWire")]
pub fn session_from_request_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let request: Value = js_bridge::wire::read_value(r, &S_SESSION_FROM_REQUEST_0)?;
        let out = &crate::port::session_from_request(request)?;
        js_bridge::wire::write_value(w, out, &S_SESSION_FROM_REQUEST_OUT)?;
        Ok(())
    })
}

static S_READ_SESSION_IDENTITY_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_READ_SESSION_IDENTITY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `readSessionIdentity` over the binary wire.
#[napi(js_name = "readSessionIdentityWire")]
pub fn read_session_identity_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sess: Value = js_bridge::wire::read_value(r, &S_READ_SESSION_IDENTITY_0)?;
        let out = &crate::port::read_session_identity(sess)?;
        js_bridge::wire::write_value(w, out, &S_READ_SESSION_IDENTITY_OUT)?;
        Ok(())
    })
}

static S_REWRITE_MIMO_BASES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `rewriteMimoBases` over the binary wire.
#[napi(js_name = "rewriteMimoBasesWire")]
pub fn rewrite_mimo_bases_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = js_bridge::wire::read_value(r, &S_REWRITE_MIMO_BASES_0)?;
        let direction: Value = js_bridge::wire::read_value(r, &S_REWRITE_MIMO_BASES_1)?;
        let origin: Value = js_bridge::wire::read_value(r, &S_REWRITE_MIMO_BASES_2)?;
        let upstream_base: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &crate::port::rewrite_mimo_bases(text, direction, origin, upstream_base)?;
        js_bridge::wire::write_value(w, out, &S_REWRITE_MIMO_BASES_OUT)?;
        Ok(())
    })
}

static S_DE_REWRITE_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DE_REWRITE_URL_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DE_REWRITE_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `deRewriteUrl` over the binary wire.
#[napi(js_name = "deRewriteUrlWire")]
pub fn de_rewrite_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_url: Value = js_bridge::wire::read_value(r, &S_DE_REWRITE_URL_0)?;
        let origin: Value = js_bridge::wire::read_value(r, &S_DE_REWRITE_URL_1)?;
        let upstream_base: Option<Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &crate::port::de_rewrite_url(raw_url, origin, upstream_base)?;
        js_bridge::wire::write_value(w, out, &S_DE_REWRITE_URL_OUT)?;
        Ok(())
    })
}

static S_IS_ACCOUNT_PROXY_PATH_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_ACCOUNT_PROXY_PATH_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isAccountProxyPath` over the binary wire.
#[napi(js_name = "isAccountProxyPathWire")]
pub fn is_account_proxy_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: Value = js_bridge::wire::read_value(r, &S_IS_ACCOUNT_PROXY_PATH_0)?;
        let out = &crate::port::is_account_proxy_path(pathname)?;
        js_bridge::wire::write_value(w, out, &S_IS_ACCOUNT_PROXY_PATH_OUT)?;
        Ok(())
    })
}

static S_IS_MIMO_TAKEOVER_PATH_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_MIMO_TAKEOVER_PATH_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isMimoTakeoverPath` over the binary wire.
#[napi(js_name = "isMimoTakeoverPathWire")]
pub fn is_mimo_takeover_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: Value = js_bridge::wire::read_value(r, &S_IS_MIMO_TAKEOVER_PATH_0)?;
        let out = &crate::port::is_mimo_takeover_path(pathname)?;
        js_bridge::wire::write_value(w, out, &S_IS_MIMO_TAKEOVER_PATH_OUT)?;
        Ok(())
    })
}

static S_TAKEOVER_UPSTREAM_PATH_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TAKEOVER_UPSTREAM_PATH_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `takeoverUpstreamPath` over the binary wire.
#[napi(js_name = "takeoverUpstreamPathWire")]
pub fn takeover_upstream_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: Value = js_bridge::wire::read_value(r, &S_TAKEOVER_UPSTREAM_PATH_0)?;
        let out = &crate::port::takeover_upstream_path(pathname)?;
        js_bridge::wire::write_value(w, out, &S_TAKEOVER_UPSTREAM_PATH_OUT)?;
        Ok(())
    })
}
