//! JS bindings for `src/app/api/provider-nodes/[id]/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `sanitizeProviderNodeBaseUrl`.
#[napi(js_name = "sanitizeProviderNodeBaseUrl")]
pub fn sanitize_provider_node_base_url(
    node_type: String,
    base_url: String,
) -> napi::Result<String> {
    run(move || {
        let out = port::sanitize_provider_node_base_url(node_type, base_url);
        Ok(out)
    })
}
