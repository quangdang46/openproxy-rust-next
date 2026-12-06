//! JS bindings for `open-sse/providers/pricing.js`: ported exports take and
//! return JSON-encoded values; table getters feed the adapter's const
//! re-exports.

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
            "FREE_MODEL_NAMESPACES" => port::table_free_namespaces(),
            "ZERO_PRICING" => port::table_zero_pricing(),
            "MODEL_PRICING" => port::table_model_pricing(),
            "PROVIDER_PRICING" => port::table_provider_pricing(),
            "PATTERN_PRICING" => port::table_pattern_pricing(),
            _ => return Err(format!("unknown table {name}")),
        };
        js_bridge::js::to_json(&v)
    })
}

/// `isFreeModel`.
#[napi(js_name = "isFreeModel")]
pub fn is_free_model(model: String) -> napi::Result<String> {
    call1(model, port::is_free_model)
}

/// `matchPattern`.
#[napi(js_name = "matchPattern")]
pub fn match_pattern(pattern: String, model: String) -> napi::Result<String> {
    call2(pattern, model, port::match_pattern)
}

/// `getPricingForModel`.
#[napi(js_name = "getPricingForModel")]
pub fn get_pricing_for_model(provider: String, model: String) -> napi::Result<String> {
    call2(provider, model, port::get_pricing_for_model)
}

/// `getDefaultPricing`.
#[napi(js_name = "getDefaultPricing")]
pub fn get_default_pricing() -> napi::Result<String> {
    run(|| {
        let out = port::get_default_pricing()?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatCost`.
#[napi(js_name = "formatCost")]
pub fn format_cost(cost: String) -> napi::Result<String> {
    call1(cost, port::format_cost)
}

/// `calculateCostFromTokens`.
#[napi(js_name = "calculateCostFromTokens")]
pub fn calculate_cost_from_tokens(tokens: String, pricing: String) -> napi::Result<String> {
    call2(tokens, pricing, port::calculate_cost_from_tokens)
}

#[napi(js_name = "FREE_MODEL_NAMESPACES")]
pub fn free_model_namespaces() -> napi::Result<String> {
    table("FREE_MODEL_NAMESPACES")
}

#[napi(js_name = "ZERO_PRICING")]
pub fn zero_pricing() -> napi::Result<String> {
    table("ZERO_PRICING")
}

#[napi(js_name = "MODEL_PRICING")]
pub fn model_pricing() -> napi::Result<String> {
    table("MODEL_PRICING")
}

#[napi(js_name = "PROVIDER_PRICING")]
pub fn provider_pricing() -> napi::Result<String> {
    table("PROVIDER_PRICING")
}

#[napi(js_name = "PATTERN_PRICING")]
pub fn pattern_pricing() -> napi::Result<String> {
    table("PATTERN_PRICING")
}
