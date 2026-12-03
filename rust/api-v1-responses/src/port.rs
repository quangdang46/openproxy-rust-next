//! The Rust port of `src/app/api/v1/responses/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]


/// Port of `OPTIONS` (`src/app/api/v1/responses/route.js:13`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/responses/route.js")
}
