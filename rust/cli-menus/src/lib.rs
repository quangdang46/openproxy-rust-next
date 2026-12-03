//! JS bindings for `cli/src/cli/menus/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `showApiKeysMenu`.
#[napi(js_name = "showApiKeysMenu")]
pub async fn show_api_keys_menu(port: f64, breadcrumb: String) -> napi::Result<String> {
    run_async(async move {
        let breadcrumb = crate::js::from_json(&breadcrumb)?;
        let out = port::show_api_keys_menu(port, breadcrumb).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `showCliToolsMenu`.
#[napi(js_name = "showCliToolsMenu")]
pub async fn show_cli_tools_menu(port: f64, breadcrumb: String) -> napi::Result<String> {
    run_async(async move {
        let breadcrumb = crate::js::from_json(&breadcrumb)?;
        let out = port::show_cli_tools_menu(port, breadcrumb).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `showCombosMenu`.
#[napi(js_name = "showCombosMenu")]
pub async fn show_combos_menu(breadcrumb: String) -> napi::Result<String> {
    run_async(async move {
        let breadcrumb = crate::js::from_json(&breadcrumb)?;
        let out = port::show_combos_menu(breadcrumb).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `showProvidersMenu`.
#[napi(js_name = "showProvidersMenu")]
pub async fn show_providers_menu(breadcrumb: String) -> napi::Result<String> {
    run_async(async move {
        let breadcrumb = crate::js::from_json(&breadcrumb)?;
        let out = port::show_providers_menu(breadcrumb).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `showSettingsMenu`.
#[napi(js_name = "showSettingsMenu")]
pub async fn show_settings_menu(breadcrumb: String) -> napi::Result<String> {
    run_async(async move {
        let breadcrumb = crate::js::from_json(&breadcrumb)?;
        let out = port::show_settings_menu(breadcrumb).await?;
        crate::js::to_json(&out)
    })
    .await
}
