//! The Rust port of `src/app/api/cli-tools/deepseek-tui-settings/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]




/// Port of `GET` (`src/app/api/cli-tools/deepseek-tui-settings/route.js:106`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `GET` from src/app/api/cli-tools/deepseek-tui-settings/route.js")
}
/// Port of `POST` (`src/app/api/cli-tools/deepseek-tui-settings/route.js:126`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn post(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `POST` from src/app/api/cli-tools/deepseek-tui-settings/route.js")
}
/// Port of `DELETE` (`src/app/api/cli-tools/deepseek-tui-settings/route.js:150`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn delete(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `DELETE` from src/app/api/cli-tools/deepseek-tui-settings/route.js")
}
