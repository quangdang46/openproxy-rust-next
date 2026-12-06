//! JS bindings for `src/lib/oauth/utils/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

use crate::{port, wire};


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

/// `generateCodeChallenge`.
#[napi(js_name = "generateCodeChallenge")]
pub fn generate_code_challenge(verifier: String) -> napi::Result<String> {
    run(move || {
        let verifier = js_bridge::js::from_json(&verifier)?;
        let out = port::generate_code_challenge(verifier)?;
        js_bridge::js::to_json(&out)
    })
}

/// `success`.
#[napi(js_name = "success")]
pub fn success(message: String) -> napi::Result<String> {
    run(move || {
        let message = js_bridge::js::from_json(&message)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::success(message, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `error`.
#[napi(js_name = "error")]
pub fn error(message: String) -> napi::Result<String> {
    run(move || {
        let message = js_bridge::js::from_json(&message)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::error(message, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `info`.
#[napi(js_name = "info")]
pub fn info(message: String) -> napi::Result<String> {
    run(move || {
        let message = js_bridge::js::from_json(&message)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::info(message, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `warn`.
#[napi(js_name = "warn")]
pub fn warn(message: String) -> napi::Result<String> {
    run(move || {
        let message = js_bridge::js::from_json(&message)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::warn(message, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `gray`.
#[napi(js_name = "gray")]
pub fn gray(message: String) -> napi::Result<String> {
    run(move || {
        let message = js_bridge::js::from_json(&message)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::gray(message, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `printSection`.
#[napi(js_name = "printSection")]
pub fn print_section(title: String) -> napi::Result<String> {
    run(move || {
        let title = js_bridge::js::from_json(&title)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::print_section(title, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `printKeyValue`.
#[napi(js_name = "printKeyValue")]
pub fn print_key_value(
    key: String,
    value: String,
    _is_success: Option<bool>,
) -> napi::Result<String> {
    run(move || {
        let key = js_bridge::js::from_json(&key)?;
        let value = js_bridge::js::from_json(&value)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::print_key_value(key, value, _is_success, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `printList`.
#[napi(js_name = "printList")]
pub fn print_list(items: String, is_success: Option<bool>) -> napi::Result<String> {
    run(move || {
        let items = js_bridge::js::from_json(&items)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::print_list(items, is_success, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `showBanner`.
#[napi(js_name = "showBanner")]
pub fn show_banner(_stdout: String) -> napi::Result<String> {
    run(move || {
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_banner(&mut _stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `showSimpleBanner`.
#[napi(js_name = "showSimpleBanner")]
pub fn show_simple_banner(_stdout: String) -> napi::Result<String> {
    run(move || {
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_simple_banner(&mut _stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `showSuccess`.
#[napi(js_name = "showSuccess")]
pub async fn show_success(_message: String) -> napi::Result<String> {
    run_async(async move {
        let _message = js_bridge::js::from_json(&_message)?;
        let out = port::show_success(_message).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `showLoading`.
#[napi(js_name = "showLoading")]
pub fn show_loading(_text: String, _stdout: String) -> napi::Result<String> {
    run(move || {
        let _text = js_bridge::js::from_json(&_text)?;
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_loading(_text, &mut _stdout) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "1".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `detectIdeInstalled`.
#[napi(js_name = "detectIdeInstalled")]
pub async fn detect_ide_installed(_provider_id: String) -> napi::Result<String> {
    run_async(async move {
        let _provider_id = js_bridge::js::from_json(&_provider_id)?;
        let out = port::detect_ide_installed(_provider_id).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `generateCodeVerifier`.
#[napi(js_name = "generateCodeVerifier")]
pub fn generate_code_verifier(_bytes: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = port::generate_code_verifier(_bytes)?;
        js_bridge::js::to_json(&out)
    })
}

/// `generatePKCE`.
#[napi(js_name = "generatePKCE")]
pub fn generate_pkce(_bytes: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = port::generate_pkce(_bytes)?;
        js_bridge::js::to_json(&out)
    })
}

/// `waitForCallback`.
#[napi(js_name = "waitForCallback")]
pub async fn wait_for_callback(_timeout_ms: Option<f64>) -> napi::Result<String> {
    run_async(async move {
        let out = port::wait_for_callback(_timeout_ms).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `registerCodexSession`.
#[napi(js_name = "registerCodexSession")]
pub fn register_codex_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_codex_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getCodexSessionStatus`.
#[napi(js_name = "getCodexSessionStatus")]
pub fn get_codex_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_codex_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `startCodexProxy`.
#[napi(js_name = "startCodexProxy")]
pub fn start_codex_proxy(_app_port: String) -> napi::Result<String> {
    run(move || {
        let _app_port = js_bridge::js::from_json(&_app_port)?;
        let out = port::start_codex_proxy(_app_port)?;
        js_bridge::js::to_json(&out)
    })
}

/// `registerXaiSession`.
#[napi(js_name = "registerXaiSession")]
pub fn register_xai_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_xai_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getXaiSessionStatus`.
#[napi(js_name = "getXaiSessionStatus")]
pub fn get_xai_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_xai_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `startXaiProxy`.
#[napi(js_name = "startXaiProxy")]
pub fn start_xai_proxy(_app_port: String) -> napi::Result<String> {
    run(move || {
        let _app_port = js_bridge::js::from_json(&_app_port)?;
        let out = port::start_xai_proxy(_app_port)?;
        js_bridge::js::to_json(&out)
    })
}

/// `registerTraeSession`.
#[napi(js_name = "registerTraeSession")]
pub fn register_trae_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_trae_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getTraeSessionStatus`.
#[napi(js_name = "getTraeSessionStatus")]
pub fn get_trae_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_trae_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `registerWindsurfSession`.
#[napi(js_name = "registerWindsurfSession")]
pub fn register_windsurf_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_windsurf_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getWindsurfSessionStatus`.
#[napi(js_name = "getWindsurfSessionStatus")]
pub fn get_windsurf_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_windsurf_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `startWindsurfProxy`.
#[napi(js_name = "startWindsurfProxy")]
pub fn start_windsurf_proxy() -> napi::Result<String> {
    run(move || {
        let out = port::start_windsurf_proxy()?;
        js_bridge::js::to_json(&out)
    })
}

/// `registerZedSession`.
#[napi(js_name = "registerZedSession")]
pub fn register_zed_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_zed_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getZedSessionStatus`.
#[napi(js_name = "getZedSessionStatus")]
pub fn get_zed_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_zed_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `startZedProxy`.
#[napi(js_name = "startZedProxy")]
pub fn start_zed_proxy(_preferred_port: Option<f64>, _stdout: String) -> napi::Result<String> {
    run(move || {
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::start_zed_proxy(_preferred_port, &mut _stdout) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "1".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `stopZedProxy`.
#[napi(js_name = "stopZedProxy")]
pub fn stop_zed_proxy(_stdout: String) -> napi::Result<String> {
    run(move || {
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::stop_zed_proxy(&mut _stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `registerXiaomiMimoSession`.
#[napi(js_name = "registerXiaomiMimoSession")]
pub fn register_xiaomi_mimo_session(_arg0: String) -> napi::Result<String> {
    run(move || {
        let _arg0 = js_bridge::js::from_json(&_arg0)?;
        let out = port::register_xiaomi_mimo_session(_arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getXiaomiMimoSessionStatus`.
#[napi(js_name = "getXiaomiMimoSessionStatus")]
pub fn get_xiaomi_mimo_session_status(_state: String) -> napi::Result<String> {
    run(move || {
        let _state = js_bridge::js::from_json(&_state)?;
        let out = port::get_xiaomi_mimo_session_status(_state)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stopXiaomiMimoProxy`.
#[napi(js_name = "stopXiaomiMimoProxy")]
pub fn stop_xiaomi_mimo_proxy(_stdout: String) -> napi::Result<String> {
    run(move || {
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::stop_xiaomi_mimo_proxy(&mut _stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&_stdout).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `spinner`.
#[napi(js_name = "spinner")]
pub fn spinner(_text: String) -> napi::Result<String> {
    run(move || {
        let _text = js_bridge::js::from_json(&_text)?;
        let out = port::spinner(_text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveZedCredentialsUrl`.
#[napi(js_name = "resolveZedCredentialsUrl")]
pub async fn resolve_zed_credentials_url() -> napi::Result<String> {
    run_async(async move {
        let out = port::resolve_zed_credentials_url().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `readZedSystemId`.
#[napi(js_name = "readZedSystemId")]
pub async fn read_zed_system_id() -> napi::Result<String> {
    run_async(async move {
        let out = port::read_zed_system_id().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `readZedIdeCredentials`.
#[napi(js_name = "readZedIdeCredentials")]
pub async fn read_zed_ide_credentials() -> napi::Result<String> {
    run_async(async move {
        let out = port::read_zed_ide_credentials().await?;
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

static S_GENERATE_CODE_CHALLENGE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GENERATE_CODE_CHALLENGE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `generateCodeChallenge` over the binary wire.
#[napi(js_name = "generateCodeChallengeWire")]
pub fn generate_code_challenge_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let verifier: serde_json::Value = js_bridge::wire::read_value(r, &S_GENERATE_CODE_CHALLENGE_0)?;
        let out = &port::generate_code_challenge(verifier)?;
        js_bridge::wire::write_value(w, out, &S_GENERATE_CODE_CHALLENGE_OUT)?;
        Ok(())
    })
}
