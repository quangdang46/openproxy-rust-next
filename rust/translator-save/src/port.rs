//! The Rust port of `src/app/api/translator/save/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/translator/save/route.js:5`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: POST stays in JS (request.json + fs writeFileSync + NextResponse)".into())
}
