//! The Rust port of `src/app/api/tunnel/tailscale-disable/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it awaits
//! `disableTailscale()` (`@/lib/tunnel` — process/network IO), fires a
//! best-effort `getSettings().then(configureTunnelMonitoring)` side effect
//! (`@/lib/localDb` + `@/shared/services/initializeApp`) and returns
//! `NextResponse.json`. The binding below exists only so the generated
//! `lib.rs` compiles; it returns `Err` and is never the source of truth —
//! `enable` rewires the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/tunnel/tailscale-disable/route.js:6`).
///
/// `js_only`: Next.js route handler — tailscale teardown + localDb read +
/// monitoring side effect + `NextResponse.json`; IO-bound.
pub async fn post() -> Result<serde_json::Value, String> {
    Err("js_only: POST is a Next.js route handler (@/lib/tunnel + localDb IO + NextResponse), stays JS-side".to_string())
}
