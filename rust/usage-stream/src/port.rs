//! The Rust port of `src/app/api/usage/stream/`.
//!
//! The sole export `GET` stays JS-side (`js_only` in rust-anything.json):
//! it builds a `ReadableStream` SSE response wired to `statsEmitter`
//! (`update`/`pending` events), `getUsageStats`/`getActiveRequests` DB IO
//! and a `setInterval` keepalive — streams, timers and module state cannot
//! cross the JSON wire. The `Err` stub exists only so the generated
//! bindings compile; `enable` must rewire `GET` to the JS original.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/stream/route.js:5`).
pub async fn get() -> Result<serde_json::Value, String> {
    Err(
        "js_only: GET — ReadableStream SSE + statsEmitter + DB IO + setInterval; stays JS"
            .to_string(),
    )
}
