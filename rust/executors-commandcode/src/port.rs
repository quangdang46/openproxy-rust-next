//! The Rust port of `open-sse/executors/commandcode.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `parseCommandCodeError` (`open-sse/executors/commandcode.js:80`).
pub fn parse_command_code_error(event: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &event;
    unimplemented!("port `parseCommandCodeError` from open-sse/executors/commandcode.js")
}

/// Port of `inspectAndWrapCommandCodeResponse` (`open-sse/executors/commandcode.js:140`).
pub async fn inspect_and_wrap_command_code_response(
    original_response: serde_json::Value,
    model: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&original_response, &model);
    unimplemented!(
        "port `inspectAndWrapCommandCodeResponse` from open-sse/executors/commandcode.js"
    )
}
