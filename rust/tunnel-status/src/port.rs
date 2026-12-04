//! The Rust port of `src/app/api/tunnel/status/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it reads a
//! process-global 3s probe cache (`global.__tunnelStatusCache`) around
//! `getTunnelStatus()`/`getTailscaleStatus()` (`@/lib/tunnel` — live
//! network/process probes) plus live `getDownloadStatus()`, then returns
//! `NextResponse.json`. Mutable module state + IO → the binding below
//! exists only so the generated `lib.rs` compiles; it returns `Err` and is
//! never the source of truth — `enable` rewires the JS original for
//! js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/tunnel/status/route.js:10`).
///
/// `js_only`: Next.js route handler — global probe cache + tunnel/tailscale
/// network probes + `NextResponse.json`; IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET is a Next.js route handler (global cache + tunnel probes + NextResponse), stays JS-side".to_string())
}
