//! The Rust port of `src/app/api/keys/[id]/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

// Every export is js_only (see rust-anything.json): the stubs below exist
// only so the crate binds; the JS wrapper keeps the original handlers.




/// Port of `GET` (`src/app/api/keys/[id]/route.js:6`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(
    request: serde_json::Value,
    arg1: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &arg1, &stdout);
    unimplemented!("port `GET` from src/app/api/keys/[id]/route.js")
}
/// Port of `PUT` (`src/app/api/keys/[id]/route.js:21`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn put(
    request: serde_json::Value,
    arg1: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &arg1, &stdout);
    unimplemented!("port `PUT` from src/app/api/keys/[id]/route.js")
}
/// Port of `DELETE` (`src/app/api/keys/[id]/route.js:50`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn delete(
    request: serde_json::Value,
    arg1: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &arg1, &stdout);
    unimplemented!("port `DELETE` from src/app/api/keys/[id]/route.js")
}
