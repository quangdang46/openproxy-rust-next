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

/// ANSI palette (`terminalUI.js:8`).
pub use port::colors;
/// `renderHeader` (`terminalUI.js:21`).
pub fn render_header(port: i64, keys: &Value, tunnel: &Value) -> String { port::render_header(port, keys, tunnel) }
/// First-render placeholder (`terminalUI.js:59`).
pub fn placeholder_header(port: i64) -> String { port::placeholder_header(port) }
