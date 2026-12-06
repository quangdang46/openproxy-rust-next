//! JS bindings for `src/lib/auth/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `createDashboardAuthToken`.
#[napi(js_name = "createDashboardAuthToken")]
pub async fn create_dashboard_auth_token(claims: String) -> napi::Result<String> {
    run_async(async move {
        let claims = js_bridge::js::from_json(&claims)?;
        let out = port::create_dashboard_auth_token(claims).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `verifyDashboardAuthToken`.
#[napi(js_name = "verifyDashboardAuthToken")]
pub async fn verify_dashboard_auth_token(token: String) -> napi::Result<String> {
    run_async(async move {
        let token = js_bridge::js::from_json(&token)?;
        let out = port::verify_dashboard_auth_token(token).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `getDashboardAuthSession`.
#[napi(js_name = "getDashboardAuthSession")]
pub async fn get_dashboard_auth_session(token: String) -> napi::Result<String> {
    run_async(async move {
        let token = js_bridge::js::from_json(&token)?;
        let out = port::get_dashboard_auth_session(token).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `setDashboardAuthCookie`.
#[napi(js_name = "setDashboardAuthCookie")]
pub async fn set_dashboard_auth_cookie(
    cookie_store: String,
    request: String,
    claims: String,
) -> napi::Result<String> {
    run_async(async move {
        let mut cookie_store = js_bridge::js::from_json(&cookie_store)?;
        let request = js_bridge::js::from_json(&request)?;
        let claims = js_bridge::js::from_json(&claims)?;
        let (ret, error): (serde_json::Value, Option<String>) = match port::set_dashboard_auth_cookie(&mut cookie_store, request, claims).await {
            Ok(_) => (js_bridge::js::undefined(), None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("0".to_string(), serde_json::to_value(&cookie_store).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `clearDashboardAuthCookie`.
#[napi(js_name = "clearDashboardAuthCookie")]
pub fn clear_dashboard_auth_cookie(cookie_store: String) -> napi::Result<String> {
    run(move || {
        let mut cookie_store = js_bridge::js::from_json(&cookie_store)?;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::clear_dashboard_auth_cookie(&mut cookie_store) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&cookie_store).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `checkLock`.
#[napi(js_name = "checkLock")]
pub fn check_lock(ip: String) -> napi::Result<String> {
    run(move || {
        let ip = js_bridge::js::from_json(&ip)?;
        let out = port::check_lock(ip)?;
        js_bridge::js::to_json(&out)
    })
}

/// `recordFail`.
#[napi(js_name = "recordFail")]
pub fn record_fail(ip: String) -> napi::Result<String> {
    run(move || {
        let ip = js_bridge::js::from_json(&ip)?;
        let out = port::record_fail(ip)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isOidcConfigured`.
#[napi(js_name = "isOidcConfigured")]
pub fn is_oidc_configured(settings: String) -> napi::Result<String> {
    run(move || {
        let settings = js_bridge::js::from_json(&settings)?;
        let out = port::is_oidc_configured(settings)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getOidcRuntimeConfig`.
#[napi(js_name = "getOidcRuntimeConfig")]
pub async fn get_oidc_runtime_config() -> napi::Result<String> {
    run_async(async move {
        let out = port::get_oidc_runtime_config().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `fetchOidcDiscovery`.
#[napi(js_name = "fetchOidcDiscovery")]
pub async fn fetch_oidc_discovery(issuer_url: String) -> napi::Result<String> {
    run_async(async move {
        let issuer_url = js_bridge::js::from_json(&issuer_url)?;
        let out = port::fetch_oidc_discovery(issuer_url).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `buildOidcAuthorizationUrl`.
#[napi(js_name = "buildOidcAuthorizationUrl")]
pub fn build_oidc_authorization_url(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::build_oidc_authorization_url(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `exchangeOidcCode`.
#[napi(js_name = "exchangeOidcCode")]
pub async fn exchange_oidc_code(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::exchange_oidc_code(arg0).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `probeOidcClientSecret`.
#[napi(js_name = "probeOidcClientSecret")]
pub async fn probe_oidc_client_secret(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::probe_oidc_client_secret(arg0).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `verifyOidcIdToken`.
#[napi(js_name = "verifyOidcIdToken")]
pub async fn verify_oidc_id_token(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::verify_oidc_id_token(arg0).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `pickOidcDisplayName`.
#[napi(js_name = "pickOidcDisplayName")]
pub fn pick_oidc_display_name(payload: String) -> napi::Result<String> {
    run(move || {
        let payload = js_bridge::js::from_json(&payload)?;
        let out = port::pick_oidc_display_name(payload)?;
        js_bridge::js::to_json(&out)
    })
}

/// `pickOidcEmail`.
#[napi(js_name = "pickOidcEmail")]
pub fn pick_oidc_email(payload: String) -> napi::Result<String> {
    run(move || {
        let payload = js_bridge::js::from_json(&payload)?;
        let out = port::pick_oidc_email(payload)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatX509Certificate`.
#[napi(js_name = "formatX509Certificate")]
pub fn format_x509_certificate(cert_str: String) -> napi::Result<String> {
    run(move || {
        let out = port::format_x509_certificate(cert_str)?;
        Ok(out)
    })
}

/// `isSamlConfigured`.
#[napi(js_name = "isSamlConfigured")]
pub fn is_saml_configured(settings: String) -> napi::Result<bool> {
    run(move || {
        let settings = js_bridge::js::from_json(&settings)?;
        let out = port::is_saml_configured(settings)?;
        Ok(out)
    })
}

/// `getSamlRuntimeConfig`.
#[napi(js_name = "getSamlRuntimeConfig")]
pub async fn get_saml_runtime_config() -> napi::Result<String> {
    run_async(async move {
        let out = port::get_saml_runtime_config().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `createSamlInstance`.
#[napi(js_name = "createSamlInstance")]
pub fn create_saml_instance(settings: String, origin: String) -> napi::Result<String> {
    run(move || {
        let settings = js_bridge::js::from_json(&settings)?;
        let origin = js_bridge::js::from_json(&origin)?;
        let out = port::create_saml_instance(settings, origin)?;
        js_bridge::js::to_json(&out)
    })
}

/// `generateSamlMetadata`.
#[napi(js_name = "generateSamlMetadata")]
pub fn generate_saml_metadata(origin: String, settings: String) -> napi::Result<String> {
    run(move || {
        let settings = js_bridge::js::from_json(&settings)?;
        let out = port::generate_saml_metadata(origin, settings)?;
        Ok(out)
    })
}

/// `pickSamlEmail`.
#[napi(js_name = "pickSamlEmail")]
pub fn pick_saml_email(profile: String, settings: String) -> napi::Result<String> {
    run(move || {
        let profile = js_bridge::js::from_json(&profile)?;
        let settings = js_bridge::js::from_json(&settings)?;
        let out = port::pick_saml_email(profile, settings)?;
        js_bridge::js::to_json(&out)
    })
}

/// `pickSamlDisplayName`.
#[napi(js_name = "pickSamlDisplayName")]
pub fn pick_saml_display_name(profile: String, settings: String) -> napi::Result<String> {
    run(move || {
        let profile = js_bridge::js::from_json(&profile)?;
        let settings = js_bridge::js::from_json(&settings)?;
        let out = port::pick_saml_display_name(profile, settings)?;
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

static S_IS_OIDC_CONFIGURED_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_OIDC_CONFIGURED_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isOidcConfigured` over the binary wire.
#[napi(js_name = "isOidcConfiguredWire")]
pub fn is_oidc_configured_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let settings: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_OIDC_CONFIGURED_0)?;
        let out = &port::is_oidc_configured(settings)?;
        js_bridge::wire::write_value(w, out, &S_IS_OIDC_CONFIGURED_OUT)?;
        Ok(())
    })
}

static S_BUILD_OIDC_AUTHORIZATION_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_OIDC_AUTHORIZATION_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildOidcAuthorizationUrl` over the binary wire.
#[napi(js_name = "buildOidcAuthorizationUrlWire")]
pub fn build_oidc_authorization_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_OIDC_AUTHORIZATION_URL_0)?;
        let out = &port::build_oidc_authorization_url(arg0)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_OIDC_AUTHORIZATION_URL_OUT)?;
        Ok(())
    })
}

static S_PICK_OIDC_DISPLAY_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_OIDC_DISPLAY_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `pickOidcDisplayName` over the binary wire.
#[napi(js_name = "pickOidcDisplayNameWire")]
pub fn pick_oidc_display_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let payload: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_OIDC_DISPLAY_NAME_0)?;
        let out = &port::pick_oidc_display_name(payload)?;
        js_bridge::wire::write_value(w, out, &S_PICK_OIDC_DISPLAY_NAME_OUT)?;
        Ok(())
    })
}

static S_PICK_OIDC_EMAIL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_OIDC_EMAIL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `pickOidcEmail` over the binary wire.
#[napi(js_name = "pickOidcEmailWire")]
pub fn pick_oidc_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let payload: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_OIDC_EMAIL_0)?;
        let out = &port::pick_oidc_email(payload)?;
        js_bridge::wire::write_value(w, out, &S_PICK_OIDC_EMAIL_OUT)?;
        Ok(())
    })
}

/// `formatX509Certificate` over the binary wire.
#[napi(js_name = "formatX509CertificateWire")]
pub fn format_x509_certificate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cert_str: String = r.string16()?;
        let out = &port::format_x509_certificate(cert_str)?;
        w.string16(out);
        Ok(())
    })
}

static S_IS_SAML_CONFIGURED_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isSamlConfigured` over the binary wire.
#[napi(js_name = "isSamlConfiguredWire")]
pub fn is_saml_configured_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let settings: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_SAML_CONFIGURED_0)?;
        let out = &port::is_saml_configured(settings)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PICK_SAML_EMAIL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_SAML_EMAIL_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_SAML_EMAIL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Str16;

/// `pickSamlEmail` over the binary wire.
#[napi(js_name = "pickSamlEmailWire")]
pub fn pick_saml_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let profile: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_SAML_EMAIL_0)?;
        let settings: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_SAML_EMAIL_1)?;
        let out = &port::pick_saml_email(profile, settings)?;
        js_bridge::wire::write_value(w, out, &S_PICK_SAML_EMAIL_OUT)?;
        Ok(())
    })
}

static S_PICK_SAML_DISPLAY_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_SAML_DISPLAY_NAME_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PICK_SAML_DISPLAY_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Str16;

/// `pickSamlDisplayName` over the binary wire.
#[napi(js_name = "pickSamlDisplayNameWire")]
pub fn pick_saml_display_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let profile: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_SAML_DISPLAY_NAME_0)?;
        let settings: serde_json::Value = js_bridge::wire::read_value(r, &S_PICK_SAML_DISPLAY_NAME_1)?;
        let out = &port::pick_saml_display_name(profile, settings)?;
        js_bridge::wire::write_value(w, out, &S_PICK_SAML_DISPLAY_NAME_OUT)?;
        Ok(())
    })
}
