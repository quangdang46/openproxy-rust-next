//! The Rust port of `open-sse/utils/streamHandler.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `createStreamController` (`open-sse/utils/streamHandler.js:18`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn create_stream_controller(
    arg0: Option<serde_json::Value>,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&arg0, &stdout);
    Err("js_only: createStreamController — ReadableStream controller + abort/disconnect callbacks — streams cannot cross; stays JS".into())
}

/// Port of `createDisconnectAwareStream` (`open-sse/utils/streamHandler.js:102`).
pub fn create_disconnect_aware_stream(
    transform_stream: serde_json::Value,
    stream_controller: serde_json::Value,
    on_abort_terminal: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&transform_stream, &stream_controller, &on_abort_terminal);
    Err("js_only: createDisconnectAwareStream — pipeThrough/tee stream wiring — streams cannot cross; stays JS".into())
}
