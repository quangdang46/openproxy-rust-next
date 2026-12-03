//! The Rust port of `src/app/api/tunnel/tailscale-check/`.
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


/// Port of `GET` (`src/app/api/tunnel/tailscale-check/route.js:37`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/tunnel/tailscale-check/route.js")
}
