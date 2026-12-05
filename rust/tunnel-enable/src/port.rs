//! The Rust port of `src/app/api/tunnel/enable/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it awaits
//! `enableTunnel()` (`@/lib/tunnel` — process/network IO), fires a
//! best-effort `getSettings().then(configureTunnelMonitoring)` side effect,
//! then awaits an 8s `setTimeout` DNS-warmup delay
//! (`DNS_WARMUP_DELAY_MS`) before returning `NextResponse.json`. The
//! binding below exists only so the generated `lib.rs` compiles; it
//! returns `Err` and is never the source of truth — `enable` rewires the JS
//! original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/tunnel/enable/route.js:8`).
///
/// `js_only`: Next.js route handler — tunnel setup + localDb read + 8s
/// timer + `NextResponse.json`; IO-bound.
pub async fn post() -> Result<serde_json::Value, String> {
    Err("js_only: POST is a Next.js route handler (@/lib/tunnel + localDb IO + timer + NextResponse), stays JS-side".to_string())
}
