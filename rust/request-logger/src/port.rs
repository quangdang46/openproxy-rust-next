//! The Rust port of `open-sse/utils/requestLogger.js`.
//!
//! Every export stays JS-side (`js_only` in `rust-anything.json`):
//! - `createRequestLogger` lazily imports `fs`/`path`, resolves `LOGS_DIR`
//!   under the data dir, and returns a logger closure — IO + closure state.
//! - `logError` appends JSON lines to `~/.9router/logs/<provider>-<date>.log`
//!   via `fs.appendFileSync` — filesystem IO.
//! - `logRequest`/`logResponse` are exported no-ops (`export function
//!   logRequest() {}`) — the bridge keeps return-nothing functions in JS
//!   because a Rust port that does nothing would pass vacuously.
//!
//! The stubs below exist only so the generated `lib.rs` compiles;
//! `index.cjs` re-exports the JS originals for every name.

#![forbid(unsafe_code)]

/// Port of `createRequestLogger` (`open-sse/utils/requestLogger.js:117`) — js_only.
pub async fn create_request_logger(
    source_format: String,
    target_format: String,
    model: String,
) -> Result<serde_json::Value, String> {
    let _ = (&source_format, &target_format, &model);
    Err("js_only: createRequestLogger — lazy fs/path import + LOGS_DIR resolution + returned logger closure — IO-bound, stays JS".into())
}

/// Port of `logError` (`open-sse/utils/requestLogger.js:234`) — js_only.
pub fn log_error(
    provider: serde_json::Value,
    arg1: serde_json::Value,
    _stdout: &mut String,
) -> Result<(), String> {
    let _ = (&provider, &arg1);
    Err("js_only: logError — fs.appendFileSync to ~/.9router/logs — IO-bound, stays JS".into())
}
