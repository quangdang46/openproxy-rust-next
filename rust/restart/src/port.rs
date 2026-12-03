//! The Rust port of `src/app/api/headroom/restart/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/headroom/restart/route.js:17`).
pub async fn post() -> Result<serde_json::Value, String> {
    unimplemented!("port `POST` from src/app/api/headroom/restart/route.js")
}
