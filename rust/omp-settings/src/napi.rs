//! JS bindings for `src/app/api/cli-tools/omp-settings/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;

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

/// `has9RouterInYml`.
#[napi(js_name = "has9RouterInYml")]
pub fn has_9_router_in_yml(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::has_9_router_in_yml(content);
        Ok(out)
    })
}

/// `buildOmpProviderYaml`.
#[napi(js_name = "buildOmpProviderYaml")]
pub fn build_omp_provider_yaml(base_url: String, api_key: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_omp_provider_yaml(base_url, api_key);
        Ok(out)
    })
}
