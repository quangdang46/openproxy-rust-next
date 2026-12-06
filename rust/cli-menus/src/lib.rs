// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// ANSI colors (`providers.js:9`).
pub use port::colors;
/// `OAUTH_PROVIDERS` (`providers.js:147`).
pub const OAUTH_PROVIDERS: &[(&str, &str)] = port::OAUTH_PROVIDERS;
/// `APIKEY_PROVIDERS` (`providers.js:159`).
pub const APIKEY_PROVIDERS: &[&str] = port::APIKEY_PROVIDERS;
/// `PROVIDER_MODELS` (`providers.js:17`).
pub const PROVIDER_MODELS: &[(&str, &[&str])] = port::PROVIDER_MODELS;
/// `getAuthType` (`providers.js:169`).
pub fn get_auth_type(provider_id: &str) -> &'static str { port::get_auth_type(provider_id) }
/// Provider alias (`providers.js:270`).
pub fn provider_alias(provider_id: &str) -> String { port::provider_alias(provider_id) }
/// `countConnectionsByProvider` (`providers.js:178`).
pub fn count_connections_by_provider(connections: &[Value]) -> Value { port::count_connections_by_provider(connections) }
/// `buildProviderHeader` (`providers.js:269`).
pub fn build_provider_header(provider_id: &str) -> String { port::build_provider_header(provider_id) }
/// `formatModel` (`combos.js:12`).
pub fn format_model(model: &Value) -> String { port::format_model(model) }
/// `formatComboLabel` (`combos.js:200`).
pub fn format_combo_label(combo: &Value) -> String { port::format_combo_label(combo) }
/// `displayApiKeys` box (`apiKeys.js:14`).
pub fn display_api_keys_box(keys: &[Value]) -> Vec<String> { port::display_api_keys_box(keys) }
