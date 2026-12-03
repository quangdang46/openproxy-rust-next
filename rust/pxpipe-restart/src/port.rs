//! All exports are js_only (see rust-anything.json) — Next.js route
//! handlers doing IO that cannot be recorded under plain Node.
//!
//! The Rust port of `src/app/api/pxpipe/restart/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/pxpipe/restart/route.js:8`).
pub async fn post() -> Result<serde_json::Value, String> {
    unimplemented!("port `POST` from src/app/api/pxpipe/restart/route.js")
}
