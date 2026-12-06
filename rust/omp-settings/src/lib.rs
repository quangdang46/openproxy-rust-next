//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. The typed API below delegates to the graduated pure
//! helpers in `port::`; IO-bound route handlers / process+fs code
//! stay in JS (`js_only` in `rust-anything.json`). `src/napi.rs`
//! (and `src/wire.rs` when present) stay behind the non-default
//! `napi-compat` feature for the JS transition; `js-bridge` is a
//! plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// `has9RouterInYml(content)` (`route.js:47`).
pub fn has_9_router_in_yml(content: String) -> bool {
    port::has_9_router_in_yml(content)
}

/// `buildOmpProviderYaml(baseUrl, apiKey)` (`route.js:53`).
pub fn build_omp_provider_yaml(base_url: String, api_key: String) -> String {
    port::build_omp_provider_yaml(base_url, api_key)
}
