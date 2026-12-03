//! The Rust port of `src/app/api/provider-nodes/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

//!
//! Every export in this unit is `js_only` (see rust-anything.json): Next.js
//! route handlers doing fs/db/child_process IO and returning `NextResponse`
//! are not portable via the JSON-value bridge (ADR-0003). The `Err` stubs
//! below exist only so the generated bindings compile; `enable` rewires the
//! JS originals.

#![forbid(unsafe_code)]



/// Port of `GET` (`src/app/api/provider-nodes/route.js:21`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `GET` from src/app/api/provider-nodes/route.js")
}
/// Port of `POST` (`src/app/api/provider-nodes/route.js:32`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn post(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `POST` from src/app/api/provider-nodes/route.js")
}
