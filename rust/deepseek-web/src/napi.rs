//! JS bindings for `open-sse/executors/deepseek-web/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;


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

/// `isThinkingModel`.
#[napi(js_name = "isThinkingModel")]
pub fn is_thinking_model(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::is_thinking_model(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isSearchModel`.
#[napi(js_name = "isSearchModel")]
pub fn is_search_model(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::is_search_model(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `cleanDeepSeekToken`.
#[napi(js_name = "cleanDeepSeekToken")]
pub fn clean_deep_seek_token(text: String) -> napi::Result<String> {
    run(move || {
        let text = js_bridge::js::from_json(&text)?;
        let out = port::clean_deep_seek_token(text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatStreamContent`.
#[napi(js_name = "formatStreamContent")]
pub fn format_stream_content(raw: String, model: String) -> napi::Result<String> {
    run(move || {
        let raw = js_bridge::js::from_json(&raw)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = port::format_stream_content(raw, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `appendSearchCitations`.
#[napi(js_name = "appendSearchCitations")]
pub fn append_search_citations(search_results: String, model: String) -> napi::Result<String> {
    run(move || {
        let search_results = js_bridge::js::from_json(&search_results)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = port::append_search_citations(search_results, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `requestDeepSeekPowChallenge`.
#[napi(js_name = "requestDeepSeekPowChallenge")]
pub async fn request_deep_seek_pow_challenge(options: String) -> napi::Result<String> {
    run_async(async move {
        let options = js_bridge::js::from_json(&options)?;
        let out = port::request_deep_seek_pow_challenge(options).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}