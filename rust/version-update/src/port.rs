//! The Rust port of `src/app/api/version/update/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/version/update/route.js:4`).
pub async fn post() -> Result<serde_json::Value, String> {
    Err("js_only: POST stays in JS (process.env + appUpdater process spawn)".into())
}
