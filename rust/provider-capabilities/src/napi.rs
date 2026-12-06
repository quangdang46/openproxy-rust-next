//! JS bindings for `open-sse/providers/capabilities.js`: ported exports take
//! and return JSON-encoded values; `getCapabilitiesForModel` is split into
//! `__resolveCapabilities`/`__refineCapabilities` so the JS adapter can invoke
//! the catalog source lazily between phases.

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

fn call1<F>(arg: String, f: F) -> napi::Result<String>
where
    F: FnOnce(serde_json::Value) -> Result<serde_json::Value, String>,
{
    run(move || {
        let arg = js_bridge::js::from_json(&arg)?;
        let out = f(arg)?;
        js_bridge::js::to_json(&out)
    })
}

fn call2<F>(a: String, b: String, f: F) -> napi::Result<String>
where
    F: FnOnce(serde_json::Value, serde_json::Value) -> Result<serde_json::Value, String>,
{
    run(move || {
        let a = js_bridge::js::from_json(&a)?;
        let b = js_bridge::js::from_json(&b)?;
        let out = f(a, b)?;
        js_bridge::js::to_json(&out)
    })
}

fn table(name: &'static str) -> napi::Result<String> {
    run(move || {
        let v = match name {
            "DEFAULT_CAPABILITIES" => port::table_default_capabilities(),
            "MODEL_CAPABILITIES" => port::table_model_capabilities(),
            "PROVIDER_CAPABILITIES" => port::table_provider_capabilities(),
            "PATTERN_CAPABILITIES" => port::table_pattern_capabilities(),
            _ => return Err(format!("unknown table {name}")),
        };
        js_bridge::js::to_json(&v)
    })
}

/// `capabilitiesFromServiceKind`.
#[napi(js_name = "capabilitiesFromServiceKind")]
pub fn capabilities_from_service_kind(kind: String) -> napi::Result<String> {
    call1(kind, port::capabilities_from_service_kind)
}

/// `isGemini4Model`.
#[napi(js_name = "isGemini4Model")]
pub fn is_gemini4_model(model: String) -> napi::Result<String> {
    call1(model, port::is_gemini4_model)
}

/// `looksLikeVisionModel` (visionPatterns.js — folded into this crate).
#[napi(js_name = "looksLikeVisionModel")]
pub fn looks_like_vision_model(model_id: String) -> napi::Result<String> {
    call1(model_id, port::looks_like_vision_model)
}

/// Stage 1 of `getCapabilitiesForModel` — internal, driven by index.cjs.
#[napi(js_name = "__resolveCapabilities")]
pub fn resolve_capabilities(provider: String, model: String) -> napi::Result<String> {
    call2(provider, model, port::resolve_capabilities)
}

/// Stage 2 of `getCapabilitiesForModel` — internal, driven by index.cjs.
#[napi(js_name = "__refineCapabilities")]
pub fn refine_capabilities(
    base: String,
    provider: String,
    model: String,
    modalities: String,
    limits: String,
) -> napi::Result<String> {
    run(move || {
        let base = js_bridge::js::from_json(&base)?;
        let provider = js_bridge::js::from_json(&provider)?;
        let model = js_bridge::js::from_json(&model)?;
        let modalities = js_bridge::js::from_json(&modalities)?;
        let limits = js_bridge::js::from_json(&limits)?;
        let out = port::refine_capabilities(base, provider, model, modalities, limits)?;
        js_bridge::js::to_json(&out)
    })
}

#[napi(js_name = "DEFAULT_CAPABILITIES")]
pub fn default_capabilities() -> napi::Result<String> {
    table("DEFAULT_CAPABILITIES")
}

#[napi(js_name = "MODEL_CAPABILITIES")]
pub fn model_capabilities() -> napi::Result<String> {
    table("MODEL_CAPABILITIES")
}

#[napi(js_name = "PROVIDER_CAPABILITIES")]
pub fn provider_capabilities() -> napi::Result<String> {
    table("PROVIDER_CAPABILITIES")
}

#[napi(js_name = "PATTERN_CAPABILITIES")]
pub fn pattern_capabilities() -> napi::Result<String> {
    table("PATTERN_CAPABILITIES")
}
