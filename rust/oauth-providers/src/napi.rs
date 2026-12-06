//! JS bindings for `src/lib/oauth/providers/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `extractJsonPath`.
#[napi(js_name = "extractJsonPath")]
pub fn extract_json_path(root: String, paths: String) -> napi::Result<String> {
    run(move || {
        let root = js_bridge::js::from_json(&root)?;
        let paths = js_bridge::js::from_json(&paths)?;
        let out = port::extract_json_path(root, paths)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getProvider`.
#[napi(js_name = "getProvider")]
pub fn get_provider(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = port::get_provider(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getProviderNames`.
#[napi(js_name = "getProviderNames")]
pub fn get_provider_names() -> napi::Result<String> {
    run(move || {
        let out = port::get_provider_names()?;
        js_bridge::js::to_json(&out)
    })
}

/// `generateAuthData`.
#[napi(js_name = "generateAuthData")]
pub async fn generate_auth_data(
    provider_name: String,
    redirect_uri: String,
    meta: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_name = js_bridge::js::from_json(&provider_name)?;
        let redirect_uri = js_bridge::js::from_json(&redirect_uri)?;
        let meta = js_bridge::js::from_json(&meta)?;
        let out = port::generate_auth_data(provider_name, redirect_uri, meta).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `exchangeTokens`.
#[napi(js_name = "exchangeTokens")]
pub async fn exchange_tokens(
    provider_name: String,
    code: String,
    redirect_uri: String,
    code_verifier: String,
    state: String,
    meta: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_name = js_bridge::js::from_json(&provider_name)?;
        let code = js_bridge::js::from_json(&code)?;
        let redirect_uri = js_bridge::js::from_json(&redirect_uri)?;
        let code_verifier = js_bridge::js::from_json(&code_verifier)?;
        let state = js_bridge::js::from_json(&state)?;
        let meta = js_bridge::js::from_json(&meta)?;
        let out = port::exchange_tokens(
            provider_name,
            code,
            redirect_uri,
            code_verifier,
            state,
            meta,
        )
        .await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `requestDeviceCode`.
#[napi(js_name = "requestDeviceCode")]
pub async fn request_device_code(
    provider_name: String,
    code_challenge: String,
    options: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_name = js_bridge::js::from_json(&provider_name)?;
        let code_challenge = js_bridge::js::from_json(&code_challenge)?;
        let options = js_bridge::js::from_json(&options)?;
        let out = port::request_device_code(provider_name, code_challenge, options).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `backfillCodexEmails`.
#[napi(js_name = "backfillCodexEmails")]
pub async fn backfill_codex_emails() -> napi::Result<String> {
    run_async(async move {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::backfill_codex_emails(&mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `createMinimaxCodeProvider`.
#[napi(js_name = "createMinimaxCodeProvider")]
pub fn create_minimax_code_provider(site: String) -> napi::Result<String> {
    run(move || {
        let site = js_bridge::js::from_json(&site)?;
        let out = port::create_minimax_code_provider(site)?;
        js_bridge::js::to_json(&out)
    })
}

/// `createQoderProvider`.
#[napi(js_name = "createQoderProvider")]
pub fn create_qoder_provider(config: String) -> napi::Result<String> {
    run(move || {
        let config = js_bridge::js::from_json(&config)?;
        let out = port::create_qoder_provider(config)?;
        js_bridge::js::to_json(&out)
    })
}

/// `generateKeyPair`.
#[napi(js_name = "generateKeyPair")]
pub fn generate_key_pair() -> napi::Result<String> {
    run(move || {
        let out = port::generate_key_pair()?;
        js_bridge::js::to_json(&out)
    })
}

/// `decryptCallback`.
#[napi(js_name = "decryptCallback")]
pub fn decrypt_callback(private_key_der: String, encrypted_b64: String) -> napi::Result<String> {
    run(move || {
        let private_key_der = js_bridge::js::from_json(&private_key_der)?;
        let out = port::decrypt_callback(private_key_der, encrypted_b64)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildAuthorizeUrl`.
#[napi(js_name = "buildAuthorizeUrl")]
pub fn build_authorize_url(
    public_key: String,
    redirect_uri: String,
    key_name: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let out = port::build_authorize_url(public_key, redirect_uri, key_name)?;
        Ok(out)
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

static S_EXTRACT_JSON_PATH_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_JSON_PATH_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_JSON_PATH_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractJsonPath` over the binary wire.
#[napi(js_name = "extractJsonPathWire")]
pub fn extract_json_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let root: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_JSON_PATH_0)?;
        let paths: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_JSON_PATH_1)?;
        let out = &port::extract_json_path(root, paths)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_JSON_PATH_OUT)?;
        Ok(())
    })
}

static S_GET_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getProvider` over the binary wire.
#[napi(js_name = "getProviderWire")]
pub fn get_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_PROVIDER_0)?;
        let out = &port::get_provider(name)?;
        js_bridge::wire::write_value(w, out, &S_GET_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_GET_PROVIDER_NAMES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getProviderNames` over the binary wire.
#[napi(js_name = "getProviderNamesWire")]
pub fn get_provider_names_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_provider_names()?;
        js_bridge::wire::write_value(w, out, &S_GET_PROVIDER_NAMES_OUT)?;
        Ok(())
    })
}

static S_CREATE_MINIMAX_CODE_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CREATE_MINIMAX_CODE_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `createMinimaxCodeProvider` over the binary wire.
#[napi(js_name = "createMinimaxCodeProviderWire")]
pub fn create_minimax_code_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let site: serde_json::Value = js_bridge::wire::read_value(r, &S_CREATE_MINIMAX_CODE_PROVIDER_0)?;
        let out = &port::create_minimax_code_provider(site)?;
        js_bridge::wire::write_value(w, out, &S_CREATE_MINIMAX_CODE_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_CREATE_QODER_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CREATE_QODER_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `createQoderProvider` over the binary wire.
#[napi(js_name = "createQoderProviderWire")]
pub fn create_qoder_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let config: serde_json::Value = js_bridge::wire::read_value(r, &S_CREATE_QODER_PROVIDER_0)?;
        let out = &port::create_qoder_provider(config)?;
        js_bridge::wire::write_value(w, out, &S_CREATE_QODER_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_GENERATE_KEY_PAIR_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Obj(&[
    ("publicKey", js_bridge::wire::Schema::Str16),
    ("privateKeyDer", js_bridge::wire::Schema::Dyn),
]);

/// `generateKeyPair` over the binary wire.
#[napi(js_name = "generateKeyPairWire")]
pub fn generate_key_pair_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::generate_key_pair()?;
        js_bridge::wire::write_value(w, out, &S_GENERATE_KEY_PAIR_OUT)?;
        Ok(())
    })
}

static S_DECRYPT_CALLBACK_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECRYPT_CALLBACK_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Obj(&[
    ("uid", js_bridge::wire::Schema::Str16),
    ("sk", js_bridge::wire::Schema::Str16),
    ("url", js_bridge::wire::Schema::OptJs(&js_bridge::wire::Schema::Str16)),
]);

/// `decryptCallback` over the binary wire.
#[napi(js_name = "decryptCallbackWire")]
pub fn decrypt_callback_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let private_key_der: serde_json::Value = js_bridge::wire::read_value(r, &S_DECRYPT_CALLBACK_0)?;
        let encrypted_b64: String = r.string16()?;
        let out = &port::decrypt_callback(private_key_der, encrypted_b64)?;
        js_bridge::wire::write_value(w, out, &S_DECRYPT_CALLBACK_OUT)?;
        Ok(())
    })
}

/// `buildAuthorizeUrl` over the binary wire.
#[napi(js_name = "buildAuthorizeUrlWire")]
pub fn build_authorize_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let public_key: String = r.string16()?;
        let redirect_uri: String = r.string16()?;
        let key_name: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::build_authorize_url(public_key, redirect_uri, key_name)?;
        w.string16(out);
        Ok(())
    })
}
