//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. The typed API below delegates to the graduated pure
//! helpers in `port::`; IO-bound route handlers / process+fs code
//! stay in JS (`js_only` in `rust-anything.json`). `src/napi.rs`
//! (and `src/wire.rs` when present) stay behind the non-default
//! `napi-compat` feature for the JS transition; `js-bridge` is a
//! plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

/// `sanitizeProviderNodeBaseUrl(nodeType, baseUrl)` — pure block from
/// `route.js:33-49`; PUT/DELETE persistence stays JS.
pub fn sanitize_provider_node_base_url(node_type: String, base_url: String) -> String {
    port::sanitize_provider_node_base_url(node_type, base_url)
}
