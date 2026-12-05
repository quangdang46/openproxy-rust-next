//! The Rust port of `src/app/api/usage/request-details/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it parses query
//! params, awaits `getRequestDetails(filter)` (`@/lib/usageDb` — SQLite/JSON
//! IO), redacts conversation payload keys, and returns `NextResponse.json`.
//! The binding below exists only so the generated `lib.rs` compiles; it
//! returns `Err` and is never the source of truth — `enable` rewires the JS
//! original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/request-details/route.js:8`).
///
/// `js_only`: Next.js route handler — query-param filtering + usageDb read +
/// payload redaction + `NextResponse.json`; IO-bound.
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: GET is a Next.js route handler (usageDb IO + redaction + NextResponse), stays JS-side".to_string())
}
