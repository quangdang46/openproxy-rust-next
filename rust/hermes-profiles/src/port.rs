//! The Rust port of `src/app/api/cli-tools/hermes-profiles/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/cli-tools/hermes-profiles/route.js:9`).
/// `js_only`: Next.js route handler delegating to `listProfiles` (fs) +
/// `NextResponse`; stays in JS.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET stays in JS (Next.js route handler, fs + NextResponse)".into())
}
