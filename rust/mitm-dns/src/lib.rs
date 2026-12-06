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
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `TOOL_HOSTS` data table (`mitmToolHosts.js:5`, re-exported by
/// `dnsConfig.js`) — the one portable export; all fs/process helpers
/// in the module stay JS.
pub fn tool_hosts() -> Value {
    port::tool_hosts()
}
