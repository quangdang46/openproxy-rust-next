//! JS bindings for `src/app/api/cli-tools/hermes-settings/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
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

/// `getHermesRoot`.
#[napi(js_name = "getHermesRoot")]
pub fn get_hermes_root(root: String) -> napi::Result<String> {
    run(move || {
        let root = js_bridge::js::from_json(&root)?;
        let out = port::get_hermes_root(root)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getProfilesRoot`.
#[napi(js_name = "getProfilesRoot")]
pub fn get_profiles_root(root: String) -> napi::Result<String> {
    run(move || {
        let root = js_bridge::js::from_json(&root)?;
        let out = port::get_profiles_root(root)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isValidProfileName`.
#[napi(js_name = "isValidProfileName")]
pub fn is_valid_profile_name(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = port::is_valid_profile_name(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveHermesHome`.
#[napi(js_name = "resolveHermesHome")]
pub fn resolve_hermes_home(profile: String, root: String) -> napi::Result<String> {
    run(move || {
        let profile = js_bridge::js::from_json(&profile)?;
        let root = js_bridge::js::from_json(&root)?;
        let out = port::resolve_hermes_home(profile, root)?;
        js_bridge::js::to_json(&out)
    })
}

/// `dirExists`.
#[napi(js_name = "dirExists")]
pub async fn dir_exists(dir: String) -> napi::Result<String> {
    run_async(async move {
        let dir = js_bridge::js::from_json(&dir)?;
        let out = port::dir_exists(dir).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `isProfileHome`.
#[napi(js_name = "isProfileHome")]
pub async fn is_profile_home(dir: String) -> napi::Result<String> {
    run_async(async move {
        let dir = js_bridge::js::from_json(&dir)?;
        let out = port::is_profile_home(dir).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `listProfiles`.
#[napi(js_name = "listProfiles")]
pub async fn list_profiles(root: String) -> napi::Result<String> {
    run_async(async move {
        let root = js_bridge::js::from_json(&root)?;
        let out = port::list_profiles(root).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `auxRoleRe`.
#[napi(js_name = "auxRoleRe")]
pub fn aux_role_re(role: String) -> napi::Result<String> {
    run(move || {
        let role = js_bridge::js::from_json(&role)?;
        let out = port::aux_role_re(role)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildModelBlock`.
#[napi(js_name = "buildModelBlock")]
pub fn build_model_block(model: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let base_url = js_bridge::js::from_json(&base_url)?;
        let out = port::build_model_block(model, base_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildDelegationBlock`.
#[napi(js_name = "buildDelegationBlock")]
pub fn build_delegation_block(model: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let base_url = js_bridge::js::from_json(&base_url)?;
        let out = port::build_delegation_block(model, base_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildAuxRoleBlock`.
#[napi(js_name = "buildAuxRoleBlock")]
pub fn build_aux_role_block(role: String, model: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let role = js_bridge::js::from_json(&role)?;
        let model = js_bridge::js::from_json(&model)?;
        let base_url = js_bridge::js::from_json(&base_url)?;
        let out = port::build_aux_role_block(role, model, base_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseModelBlock`.
#[napi(js_name = "parseModelBlock")]
pub fn parse_model_block(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::parse_model_block(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `upsertModelBlock`.
#[napi(js_name = "upsertModelBlock")]
pub fn upsert_model_block(yaml: String, new_block: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let new_block = js_bridge::js::from_json(&new_block)?;
        let out = port::upsert_model_block(yaml, new_block)?;
        js_bridge::js::to_json(&out)
    })
}

/// `upsertDelegationBlock`.
#[napi(js_name = "upsertDelegationBlock")]
pub fn upsert_delegation_block(yaml: String, new_block: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let new_block = js_bridge::js::from_json(&new_block)?;
        let out = port::upsert_delegation_block(yaml, new_block)?;
        js_bridge::js::to_json(&out)
    })
}

/// `removeDelegationBlock`.
#[napi(js_name = "removeDelegationBlock")]
pub fn remove_delegation_block(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::remove_delegation_block(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `upsertAuxRole`.
#[napi(js_name = "upsertAuxRole")]
pub fn upsert_aux_role(yaml: String, role: String, role_block: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let role = js_bridge::js::from_json(&role)?;
        let role_block = js_bridge::js::from_json(&role_block)?;
        let out = port::upsert_aux_role(yaml, role, role_block)?;
        js_bridge::js::to_json(&out)
    })
}

/// `removeAuxRole`.
#[napi(js_name = "removeAuxRole")]
pub fn remove_aux_role(yaml: String, role: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let role = js_bridge::js::from_json(&role)?;
        let out = port::remove_aux_role(yaml, role)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseAuxRoles`.
#[napi(js_name = "parseAuxRoles")]
pub fn parse_aux_roles(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::parse_aux_roles(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseDelegationBlock`.
#[napi(js_name = "parseDelegationBlock")]
pub fn parse_delegation_block(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::parse_delegation_block(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `removeModelBlock`.
#[napi(js_name = "removeModelBlock")]
pub fn remove_model_block(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::remove_model_block(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `upsertEnvVar`.
#[napi(js_name = "upsertEnvVar")]
pub fn upsert_env_var(env_text: String, key: String, value: String) -> napi::Result<String> {
    run(move || {
        let env_text = js_bridge::js::from_json(&env_text)?;
        let key = js_bridge::js::from_json(&key)?;
        let value = js_bridge::js::from_json(&value)?;
        let out = port::upsert_env_var(env_text, key, value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `removeEnvVar`.
#[napi(js_name = "removeEnvVar")]
pub fn remove_env_var(env_text: String, key: String) -> napi::Result<String> {
    run(move || {
        let env_text = js_bridge::js::from_json(&env_text)?;
        let key = js_bridge::js::from_json(&key)?;
        let out = port::remove_env_var(env_text, key)?;
        js_bridge::js::to_json(&out)
    })
}

/// `has9RouterConfig`.
#[napi(js_name = "has9RouterConfig")]
pub fn has9_router_config(model_cfg: String) -> napi::Result<String> {
    run(move || {
        let model_cfg = js_bridge::js::from_json(&model_cfg)?;
        let out = port::has9_router_config(model_cfg)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isCustomBlock`.
#[napi(js_name = "isCustomBlock")]
pub fn is_custom_block(cfg: String) -> napi::Result<String> {
    run(move || {
        let cfg = js_bridge::js::from_json(&cfg)?;
        let out = port::is_custom_block(cfg)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseSttBlock`.
#[napi(js_name = "parseSttBlock")]
pub fn parse_stt_block(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::parse_stt_block(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `is9RouterStt`.
#[napi(js_name = "is9RouterStt")]
pub fn is9_router_stt(cfg: String) -> napi::Result<String> {
    run(move || {
        let cfg = js_bridge::js::from_json(&cfg)?;
        let out = port::is9_router_stt(cfg)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildSttBlock`.
#[napi(js_name = "buildSttBlock")]
pub fn build_stt_block(model: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let base_url = js_bridge::js::from_json(&base_url)?;
        let out = port::build_stt_block(model, base_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `upsertStt9Router`.
#[napi(js_name = "upsertStt9Router")]
pub fn upsert_stt9_router(yaml: String, model: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let model = js_bridge::js::from_json(&model)?;
        let base_url = js_bridge::js::from_json(&base_url)?;
        let out = port::upsert_stt9_router(yaml, model, base_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `removeStt9Router`.
#[napi(js_name = "removeStt9Router")]
pub fn remove_stt9_router(yaml: String) -> napi::Result<String> {
    run(move || {
        let yaml = js_bridge::js::from_json(&yaml)?;
        let out = port::remove_stt9_router(yaml)?;
        js_bridge::js::to_json(&out)
    })
}

/// `GET`.
#[napi(js_name = "GET")]
pub async fn get(request: String) -> napi::Result<String> {
    run_async(async move {
        let request = js_bridge::js::from_json(&request)?;
        let out = port::get(request).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `POST`.
#[napi(js_name = "POST")]
pub async fn post(request: String) -> napi::Result<String> {
    run_async(async move {
        let request = js_bridge::js::from_json(&request)?;
        let out = port::post(request).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `DELETE`.
#[napi(js_name = "DELETE")]
pub async fn delete(request: String) -> napi::Result<String> {
    run_async(async move {
        let request = js_bridge::js::from_json(&request)?;
        let out = port::delete(request).await?;
        js_bridge::js::to_json(&out)
    })
    .await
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

static S_GET_HERMES_ROOT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_HERMES_ROOT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getHermesRoot` over the binary wire.
#[napi(js_name = "getHermesRootWire")]
pub fn get_hermes_root_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let root: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_HERMES_ROOT_0)?;
        let out = &port::get_hermes_root(root)?;
        js_bridge::wire::write_value(w, out, &S_GET_HERMES_ROOT_OUT)?;
        Ok(())
    })
}

static S_GET_PROFILES_ROOT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_PROFILES_ROOT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getProfilesRoot` over the binary wire.
#[napi(js_name = "getProfilesRootWire")]
pub fn get_profiles_root_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let root: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_PROFILES_ROOT_0)?;
        let out = &port::get_profiles_root(root)?;
        js_bridge::wire::write_value(w, out, &S_GET_PROFILES_ROOT_OUT)?;
        Ok(())
    })
}

static S_IS_VALID_PROFILE_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_VALID_PROFILE_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isValidProfileName` over the binary wire.
#[napi(js_name = "isValidProfileNameWire")]
pub fn is_valid_profile_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_VALID_PROFILE_NAME_0)?;
        let out = &port::is_valid_profile_name(name)?;
        js_bridge::wire::write_value(w, out, &S_IS_VALID_PROFILE_NAME_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_HERMES_HOME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_HERMES_HOME_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RESOLVE_HERMES_HOME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveHermesHome` over the binary wire.
#[napi(js_name = "resolveHermesHomeWire")]
pub fn resolve_hermes_home_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let profile: serde_json::Value = js_bridge::wire::read_value(r, &S_RESOLVE_HERMES_HOME_0)?;
        let root: serde_json::Value = js_bridge::wire::read_value(r, &S_RESOLVE_HERMES_HOME_1)?;
        let out = &port::resolve_hermes_home(profile, root)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_HERMES_HOME_OUT)?;
        Ok(())
    })
}

static S_AUX_ROLE_RE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_AUX_ROLE_RE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `auxRoleRe` over the binary wire.
#[napi(js_name = "auxRoleReWire")]
pub fn aux_role_re_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let role: serde_json::Value = js_bridge::wire::read_value(r, &S_AUX_ROLE_RE_0)?;
        let out = &port::aux_role_re(role)?;
        js_bridge::wire::write_value(w, out, &S_AUX_ROLE_RE_OUT)?;
        Ok(())
    })
}

static S_BUILD_MODEL_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_MODEL_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_MODEL_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildModelBlock` over the binary wire.
#[napi(js_name = "buildModelBlockWire")]
pub fn build_model_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_MODEL_BLOCK_0)?;
        let base_url: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_MODEL_BLOCK_1)?;
        let out = &port::build_model_block(model, base_url)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_MODEL_BLOCK_OUT)?;
        Ok(())
    })
}

static S_BUILD_DELEGATION_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_DELEGATION_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_DELEGATION_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildDelegationBlock` over the binary wire.
#[napi(js_name = "buildDelegationBlockWire")]
pub fn build_delegation_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_DELEGATION_BLOCK_0)?;
        let base_url: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_DELEGATION_BLOCK_1)?;
        let out = &port::build_delegation_block(model, base_url)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_DELEGATION_BLOCK_OUT)?;
        Ok(())
    })
}

static S_BUILD_AUX_ROLE_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_AUX_ROLE_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_AUX_ROLE_BLOCK_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_AUX_ROLE_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildAuxRoleBlock` over the binary wire.
#[napi(js_name = "buildAuxRoleBlockWire")]
pub fn build_aux_role_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let role: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_AUX_ROLE_BLOCK_0)?;
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_AUX_ROLE_BLOCK_1)?;
        let base_url: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_AUX_ROLE_BLOCK_2)?;
        let out = &port::build_aux_role_block(role, model, base_url)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_AUX_ROLE_BLOCK_OUT)?;
        Ok(())
    })
}

static S_PARSE_MODEL_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_MODEL_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseModelBlock` over the binary wire.
#[napi(js_name = "parseModelBlockWire")]
pub fn parse_model_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_MODEL_BLOCK_0)?;
        let out = &port::parse_model_block(yaml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_MODEL_BLOCK_OUT)?;
        Ok(())
    })
}

static S_UPSERT_MODEL_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_MODEL_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_MODEL_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `upsertModelBlock` over the binary wire.
#[napi(js_name = "upsertModelBlockWire")]
pub fn upsert_model_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_MODEL_BLOCK_0)?;
        let new_block: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_MODEL_BLOCK_1)?;
        let out = &port::upsert_model_block(yaml, new_block)?;
        js_bridge::wire::write_value(w, out, &S_UPSERT_MODEL_BLOCK_OUT)?;
        Ok(())
    })
}

static S_UPSERT_DELEGATION_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_DELEGATION_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_DELEGATION_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `upsertDelegationBlock` over the binary wire.
#[napi(js_name = "upsertDelegationBlockWire")]
pub fn upsert_delegation_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_DELEGATION_BLOCK_0)?;
        let new_block: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_DELEGATION_BLOCK_1)?;
        let out = &port::upsert_delegation_block(yaml, new_block)?;
        js_bridge::wire::write_value(w, out, &S_UPSERT_DELEGATION_BLOCK_OUT)?;
        Ok(())
    })
}

static S_REMOVE_DELEGATION_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_DELEGATION_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `removeDelegationBlock` over the binary wire.
#[napi(js_name = "removeDelegationBlockWire")]
pub fn remove_delegation_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_DELEGATION_BLOCK_0)?;
        let out = &port::remove_delegation_block(yaml)?;
        js_bridge::wire::write_value(w, out, &S_REMOVE_DELEGATION_BLOCK_OUT)?;
        Ok(())
    })
}

static S_UPSERT_AUX_ROLE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_AUX_ROLE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_AUX_ROLE_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_AUX_ROLE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `upsertAuxRole` over the binary wire.
#[napi(js_name = "upsertAuxRoleWire")]
pub fn upsert_aux_role_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_AUX_ROLE_0)?;
        let role: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_AUX_ROLE_1)?;
        let role_block: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_AUX_ROLE_2)?;
        let out = &port::upsert_aux_role(yaml, role, role_block)?;
        js_bridge::wire::write_value(w, out, &S_UPSERT_AUX_ROLE_OUT)?;
        Ok(())
    })
}

static S_REMOVE_AUX_ROLE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_AUX_ROLE_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_AUX_ROLE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `removeAuxRole` over the binary wire.
#[napi(js_name = "removeAuxRoleWire")]
pub fn remove_aux_role_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_AUX_ROLE_0)?;
        let role: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_AUX_ROLE_1)?;
        let out = &port::remove_aux_role(yaml, role)?;
        js_bridge::wire::write_value(w, out, &S_REMOVE_AUX_ROLE_OUT)?;
        Ok(())
    })
}

static S_PARSE_AUX_ROLES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_AUX_ROLES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseAuxRoles` over the binary wire.
#[napi(js_name = "parseAuxRolesWire")]
pub fn parse_aux_roles_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_AUX_ROLES_0)?;
        let out = &port::parse_aux_roles(yaml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_AUX_ROLES_OUT)?;
        Ok(())
    })
}

static S_PARSE_DELEGATION_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_DELEGATION_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseDelegationBlock` over the binary wire.
#[napi(js_name = "parseDelegationBlockWire")]
pub fn parse_delegation_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_DELEGATION_BLOCK_0)?;
        let out = &port::parse_delegation_block(yaml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_DELEGATION_BLOCK_OUT)?;
        Ok(())
    })
}

static S_REMOVE_MODEL_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_MODEL_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `removeModelBlock` over the binary wire.
#[napi(js_name = "removeModelBlockWire")]
pub fn remove_model_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_MODEL_BLOCK_0)?;
        let out = &port::remove_model_block(yaml)?;
        js_bridge::wire::write_value(w, out, &S_REMOVE_MODEL_BLOCK_OUT)?;
        Ok(())
    })
}

static S_UPSERT_ENV_VAR_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_ENV_VAR_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_ENV_VAR_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_ENV_VAR_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `upsertEnvVar` over the binary wire.
#[napi(js_name = "upsertEnvVarWire")]
pub fn upsert_env_var_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let env_text: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_ENV_VAR_0)?;
        let key: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_ENV_VAR_1)?;
        let value: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_ENV_VAR_2)?;
        let out = &port::upsert_env_var(env_text, key, value)?;
        js_bridge::wire::write_value(w, out, &S_UPSERT_ENV_VAR_OUT)?;
        Ok(())
    })
}

static S_REMOVE_ENV_VAR_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_ENV_VAR_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_ENV_VAR_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `removeEnvVar` over the binary wire.
#[napi(js_name = "removeEnvVarWire")]
pub fn remove_env_var_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let env_text: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_ENV_VAR_0)?;
        let key: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_ENV_VAR_1)?;
        let out = &port::remove_env_var(env_text, key)?;
        js_bridge::wire::write_value(w, out, &S_REMOVE_ENV_VAR_OUT)?;
        Ok(())
    })
}

static S_HAS9_ROUTER_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_HAS9_ROUTER_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `has9RouterConfig` over the binary wire.
#[napi(js_name = "has9RouterConfigWire")]
pub fn has9_router_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model_cfg: serde_json::Value = js_bridge::wire::read_value(r, &S_HAS9_ROUTER_CONFIG_0)?;
        let out = &port::has9_router_config(model_cfg)?;
        js_bridge::wire::write_value(w, out, &S_HAS9_ROUTER_CONFIG_OUT)?;
        Ok(())
    })
}

static S_IS_CUSTOM_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_CUSTOM_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isCustomBlock` over the binary wire.
#[napi(js_name = "isCustomBlockWire")]
pub fn is_custom_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cfg: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_CUSTOM_BLOCK_0)?;
        let out = &port::is_custom_block(cfg)?;
        js_bridge::wire::write_value(w, out, &S_IS_CUSTOM_BLOCK_OUT)?;
        Ok(())
    })
}

static S_PARSE_STT_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_STT_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseSttBlock` over the binary wire.
#[napi(js_name = "parseSttBlockWire")]
pub fn parse_stt_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_STT_BLOCK_0)?;
        let out = &port::parse_stt_block(yaml)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_STT_BLOCK_OUT)?;
        Ok(())
    })
}

static S_IS9_ROUTER_STT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS9_ROUTER_STT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `is9RouterStt` over the binary wire.
#[napi(js_name = "is9RouterSttWire")]
pub fn is9_router_stt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cfg: serde_json::Value = js_bridge::wire::read_value(r, &S_IS9_ROUTER_STT_0)?;
        let out = &port::is9_router_stt(cfg)?;
        js_bridge::wire::write_value(w, out, &S_IS9_ROUTER_STT_OUT)?;
        Ok(())
    })
}

static S_BUILD_STT_BLOCK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_STT_BLOCK_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_STT_BLOCK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildSttBlock` over the binary wire.
#[napi(js_name = "buildSttBlockWire")]
pub fn build_stt_block_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_STT_BLOCK_0)?;
        let base_url: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_STT_BLOCK_1)?;
        let out = &port::build_stt_block(model, base_url)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_STT_BLOCK_OUT)?;
        Ok(())
    })
}

static S_UPSERT_STT9_ROUTER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_STT9_ROUTER_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_STT9_ROUTER_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UPSERT_STT9_ROUTER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `upsertStt9Router` over the binary wire.
#[napi(js_name = "upsertStt9RouterWire")]
pub fn upsert_stt9_router_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_STT9_ROUTER_0)?;
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_STT9_ROUTER_1)?;
        let base_url: serde_json::Value = js_bridge::wire::read_value(r, &S_UPSERT_STT9_ROUTER_2)?;
        let out = &port::upsert_stt9_router(yaml, model, base_url)?;
        js_bridge::wire::write_value(w, out, &S_UPSERT_STT9_ROUTER_OUT)?;
        Ok(())
    })
}

static S_REMOVE_STT9_ROUTER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_REMOVE_STT9_ROUTER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `removeStt9Router` over the binary wire.
#[napi(js_name = "removeStt9RouterWire")]
pub fn remove_stt9_router_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let yaml: serde_json::Value = js_bridge::wire::read_value(r, &S_REMOVE_STT9_ROUTER_0)?;
        let out = &port::remove_stt9_router(yaml)?;
        js_bridge::wire::write_value(w, out, &S_REMOVE_STT9_ROUTER_OUT)?;
        Ok(())
    })
}
