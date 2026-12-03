//! The Rust port of `open-sse/utils/ollamaTransform.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `transformToOllama` (`open-sse/utils/ollamaTransform.js:2`).
pub fn transform_to_ollama(
    response: serde_json::Value,
    model: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&response, &model);
    Err("js_only: transformToOllama — returns a web TransformStream/Response pipeline — streams cannot cross the bridge; stays JS".into())
}
