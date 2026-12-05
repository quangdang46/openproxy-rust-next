//! The Rust port of `open-sse/executors/chatgptWebTools.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `buildToolModeResponse` (`open-sse/executors/chatgptWebTools.js:106`).
pub async fn build_tool_mode_response(
    buffered_json: serde_json::Value,
    requested_tools: serde_json::Value,
    stream: serde_json::Value,
    meta: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&buffered_json, &requested_tools, &stream, &meta);
    Err("js_only: buildToolModeResponse — takes/returns fetch `Response` objects and ReadableStream (applyToolCallsToJsonResponse/toolCompletionToSseStream) plus delegates to translator/webTools.js buildToolAwareResult (ported in rust/web-tools, no path-dep) — streams/Response cannot cross the JSON wire; stays JS-side".into())
}
