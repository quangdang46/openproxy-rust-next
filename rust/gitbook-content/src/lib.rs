//! JS bindings for `gitbook/lib/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `loadContent`.
#[napi(js_name = "loadContent")]
pub fn load_content(lang: String, slug: Option<String>) -> napi::Result<String> {
    run(move || {
        let lang = crate::js::from_json(&lang)?;
        let out = port::load_content(lang, slug)?;
        crate::js::to_json(&out)
    })
}

/// `getAllSlugs`.
#[napi(js_name = "getAllSlugs")]
pub fn get_all_slugs(lang: String) -> napi::Result<String> {
    run(move || {
        let lang = crate::js::from_json(&lang)?;
        let out = port::get_all_slugs(lang)?;
        crate::js::to_json(&out)
    })
}
