//! The Rust port of `src/app/api/v1/search/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

// Every export is js_only (see rust-anything.json): the stubs below exist
// only so the crate binds; the JS wrapper keeps the original handlers.



/// Port of `OPTIONS` (`src/app/api/v1/search/route.js:6`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/search/route.js")
}
/// Port of `POST` (`src/app/api/v1/search/route.js:19`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/v1/search/route.js")
}
