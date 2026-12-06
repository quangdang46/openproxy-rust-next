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

/// `maskKey` (`connect.js:90`).
pub fn mask_key(key: &str) -> String {
    port::mask_key(key)
}

/// `parseArgs` (`show.js:29`).
pub fn parse_args(argv: &[String]) -> Result<port::ShowOpts, String> {
    port::parse_args(argv)
}

/// `inspect` record normalisation (`show.js:46`).
pub fn inspect_record(id: &str, name: &str, files: &[String], show_result: &Result<Value, String>) -> Value {
    port::inspect_record(id, name, files, show_result)
}

/// `printRecord` lines (`show.js:62`).
pub fn print_record(r: &Value) -> Vec<String> {
    port::print_record(r)
}

/// Any-record-errored (`show.js:98`).
pub fn has_error(records: &[Value]) -> bool {
    port::has_error(records)
}
