//! The Rust port of `src/app/api/usage/chart/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/chart/route.js:6`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: GET stays in JS (usageDb getChartData + NextResponse)".into())
}
