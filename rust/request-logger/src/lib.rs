//! JS bindings for `open-sse/utils/requestLogger.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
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

/// `createRequestLogger`.
#[napi(js_name = "createRequestLogger")]
pub async fn create_request_logger(
    source_format: String,
    target_format: String,
    model: String,
) -> napi::Result<String> {
    run_async(async move {
        let out = port::create_request_logger(source_format, target_format, model).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `logError`.
#[napi(js_name = "logError")]
pub fn log_error(provider: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let provider = crate::js::from_json(&provider)?;
        let arg1 = crate::js::from_json(&arg1)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::log_error(provider, arg1, &mut stdout) {
                Ok(_) => (crate::js::undefined(), None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}
