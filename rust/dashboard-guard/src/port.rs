//! The Rust port of `src/dashboardGuard.js`.
//!
//! All exports stay JS-side (`js_only` in rust-anything.json): every
//! exported function takes a Next.js `NextRequest` whose behavior depends
//! on methods that cannot cross the JSON wire — `request.headers.get(...)`,
//! `request.cookies.get(...)`, `request.nextUrl`, `request.url` — plus
//! `process.env` reads (`NINEROUTER_PEER_TOKEN`, `NODE_ENV`), the SQLite
//! settings store, JWT verification and `NextResponse` construction. The
//! pure helpers (`isLoopbackHostname`, `isPublicLlmApi`, `extractApiKey`,
//! path tables) are module-private, so they have no bridge surface.
//! The bindings below exist only so the generated `lib.rs` compiles; they
//! are never reached because `index.cjs` re-exports the JS originals for
//! js_only exports at enable time.

#![forbid(unsafe_code)]




/// Port of `isLocalRequest` (`src/dashboardGuard.js:127`).
pub fn is_local_request(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `isLocalRequest` from src/dashboardGuard.js")
}
/// Port of `proxy` (`src/dashboardGuard.js:211`).
pub async fn proxy(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `proxy` from src/dashboardGuard.js")
}
/// Port of `isAuthenticated` (`src/dashboardGuard.js:188`).
pub async fn is_authenticated(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `isAuthenticated` from src/dashboardGuard.js")
}
