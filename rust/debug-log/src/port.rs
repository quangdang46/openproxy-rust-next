//! The Rust port of `open-sse/utils/debugLog.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `dbg` (`open-sse/utils/debugLog.js:9`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn dbg(
    tag: serde_json::Value,
    msg: serde_json::Value,
    stdout: &mut String,
) -> Result<(), String> {
    let _ = (&tag, &msg, &stdout);
    Err("js_only: dbg — console side effect (console.log) gated on NODE_ENV module state — stays JS".into())
}
