//! The Rust port of `src/app/api/tunnel/tailscale-install/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it reads
//! `request.json()`, probes `os.platform()`/`execSync("which brew")`,
//! resolves a sudo password from the body/`getCachedPassword()`/
//! `loadEncryptedPassword()` (`@/mitm/manager` — encrypted-secret IO), runs
//! `installTailscale` (`@/lib/tunnel`) inside a `ReadableStream` SSE
//! response, and calls `initDbHooks` at module load. Streams +
//! child_process + secret IO → the binding below exists only so the
//! generated `lib.rs` compiles; it returns `Err` and is never the source of
//! truth — `enable` rewires the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/tunnel/tailscale-install/route.js:17`).
///
/// `js_only`: Next.js route handler — request body + os/execSync probes +
/// sudo-password IO + `installTailscale` + SSE `ReadableStream`; IO-bound.
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: POST is a Next.js route handler (execSync/os + sudo password + SSE stream), stays JS-side".to_string())
}
