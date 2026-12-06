//! JS bindings for `open-sse/services/tokenRefresh/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `refreshXaiToken`.
#[napi(js_name = "refreshXaiToken")]
pub async fn refresh_xai_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_xai_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshAccessToken`.
#[napi(js_name = "refreshAccessToken")]
pub async fn refresh_access_token(
    provider: String,
    refresh_token: String,
    credentials: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider = js_bridge::js::from_json(&provider)?;
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_access_token(provider, refresh_token, credentials, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshKimiToken`.
#[napi(js_name = "refreshKimiToken")]
pub async fn refresh_kimi_token(
    refresh_token: String,
    credentials: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_kimi_token(refresh_token, credentials, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshClineToken`.
#[napi(js_name = "refreshClineToken")]
pub async fn refresh_cline_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_cline_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshClaudeOAuthToken`.
#[napi(js_name = "refreshClaudeOAuthToken")]
pub async fn refresh_claude_o_auth_token(
    refresh_token: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_claude_o_auth_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshGoogleToken`.
#[napi(js_name = "refreshGoogleToken")]
pub async fn refresh_google_token(
    refresh_token: String,
    client_id: String,
    client_secret: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let client_id = js_bridge::js::from_json(&client_id)?;
        let client_secret = js_bridge::js::from_json(&client_secret)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_google_token(refresh_token, client_id, client_secret, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `classifyOAuthRefreshError`.
#[napi(js_name = "classifyOAuthRefreshError")]
pub fn classify_o_auth_refresh_error(
    error_text: Option<String>,
    status: Option<f64>,
) -> napi::Result<String> {
    run(move || {
        let out = port::classify_o_auth_refresh_error(error_text, status)?;
        js_bridge::js::to_json(&out)
    })
}

/// `refreshCodexToken`.
#[napi(js_name = "refreshCodexToken")]
pub async fn refresh_codex_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_codex_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshKiroToken`.
#[napi(js_name = "refreshKiroToken")]
pub async fn refresh_kiro_token(
    refresh_token: String,
    provider_specific_data: String,
    log: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let provider_specific_data = js_bridge::js::from_json(&provider_specific_data)?;
        let log = js_bridge::js::from_json(&log)?;
        let proxy_options = js_bridge::js::from_json(&proxy_options)?;
        let out =
            port::refresh_kiro_token(refresh_token, provider_specific_data, log, proxy_options)
                .await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshIflowToken`.
#[napi(js_name = "refreshIflowToken")]
pub async fn refresh_iflow_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_iflow_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshGitHubToken`.
#[napi(js_name = "refreshGitHubToken")]
pub async fn refresh_git_hub_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_git_hub_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshCopilotToken`.
#[napi(js_name = "refreshCopilotToken")]
pub async fn refresh_copilot_token(
    github_access_token: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let github_access_token = js_bridge::js::from_json(&github_access_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_copilot_token(github_access_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshCodebuddyToken`.
#[napi(js_name = "refreshCodebuddyToken")]
pub async fn refresh_codebuddy_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_codebuddy_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshCodebuddyIntlToken`.
#[napi(js_name = "refreshCodebuddyIntlToken")]
pub async fn refresh_codebuddy_intl_token(
    refresh_token: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_codebuddy_intl_token(refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshTraeToken`.
#[napi(js_name = "refreshTraeToken")]
pub async fn refresh_trae_token(
    refresh_token: String,
    credentials: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_trae_token(refresh_token, credentials, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshZedToken`.
#[napi(js_name = "refreshZedToken")]
pub fn refresh_zed_token() -> napi::Result<String> {
    run(move || {
        let out = port::refresh_zed_token()?;
        js_bridge::js::to_json(&out)
    })
}

/// `refreshWindsurfToken`.
#[napi(js_name = "refreshWindsurfToken")]
pub async fn refresh_windsurf_token(credentials: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_windsurf_token(credentials, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshMiniMaxCodeToken`.
#[napi(js_name = "refreshMiniMaxCodeToken")]
pub async fn refresh_mini_max_code_token(
    provider: String,
    refresh_token: String,
    log: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider = js_bridge::js::from_json(&provider)?;
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_mini_max_code_token(provider, refresh_token, log).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `refreshNousToken`.
#[napi(js_name = "refreshNousToken")]
pub async fn refresh_nous_token(refresh_token: String, log: String) -> napi::Result<String> {
    run_async(async move {
        let refresh_token = js_bridge::js::from_json(&refresh_token)?;
        let log = js_bridge::js::from_json(&log)?;
        let out = port::refresh_nous_token(refresh_token, log).await?;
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

static S_CLASSIFY_O_AUTH_REFRESH_ERROR_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `classifyOAuthRefreshError` over the binary wire.
#[napi(js_name = "classifyOAuthRefreshErrorWire")]
pub fn classify_o_auth_refresh_error_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let error_text: Option<String> = r.opt_js(|r| r.string16())?;
        let status: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::classify_o_auth_refresh_error(error_text, status)?;
        js_bridge::wire::write_value(w, out, &S_CLASSIFY_O_AUTH_REFRESH_ERROR_OUT)?;
        Ok(())
    })
}

static S_REFRESH_ZED_TOKEN_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `refreshZedToken` over the binary wire.
#[napi(js_name = "refreshZedTokenWire")]
pub fn refresh_zed_token_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::refresh_zed_token()?;
        js_bridge::wire::write_value(w, out, &S_REFRESH_ZED_TOKEN_OUT)?;
        Ok(())
    })
}
