//! JS bindings for `open-sse/services/tokenRefresh.js` — the pure
//! synchronous exports (`isUnrecoverableRefreshError`, `getRefreshLeadMs`,
//! `parseVertexSaJson` shape check, `formatProviderCredentials`).
//! Provider refresh calls, vertex token minting, and retry orchestration
//! stay JS-side.
//!
//! Preserved verbatim from the rust-anything scaffold for the
//! `napi-compat` transition feature - do not extend; scheduled for
//! deletion with the feature (see `Cargo.toml`).

#![allow(dead_code)]

use napi_derive::napi;

use crate::port;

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

macro_rules! json_fn1 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(arg0: String) -> napi::Result<String> {
            run(move || {
                let v = js_bridge::js::from_json(&arg0)?;
                let out = port::$rust(v)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

macro_rules! json_fn2 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(arg0: String, arg1: String) -> napi::Result<String> {
            run(move || {
                let a = js_bridge::js::from_json(&arg0)?;
                let b = js_bridge::js::from_json(&arg1)?;
                let out = port::$rust(a, b)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

json_fn1!(
    is_unrecoverable_refresh_error,
    "isUnrecoverableRefreshError"
);
json_fn1!(get_refresh_lead_ms, "getRefreshLeadMs");
json_fn1!(parse_vertex_sa_json_value, "parseVertexSaJsonValue");
json_fn2!(format_provider_credentials, "formatProviderCredentials");
