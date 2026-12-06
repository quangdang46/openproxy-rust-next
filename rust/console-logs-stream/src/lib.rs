// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (a function
// in `port::` returning `js_only` is called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Init SSE frame (`route.js:27`).
pub fn init_frame(buffered: &[Value]) -> Option<String> {
    port::init_frame(buffered)
}

/// Single-line SSE frame (`route.js:34`).
pub fn line_frame(line: &str) -> String {
    port::line_frame(line)
}

/// Batch SSE frame (`route.js:41`).
pub fn lines_frame(lines: &Value) -> Option<String> {
    port::lines_frame(lines)
}

/// Clear SSE frame (`route.js:50`).
pub fn clear_frame() -> String {
    port::clear_frame()
}
