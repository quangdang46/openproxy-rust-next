//! The Rust port of `src/app/api/v1/models/`.
//!
//! Every export is a Next.js route handler bound to request/Response objects and
//! IO (fs, SQLite, child_process, network, streams). All of them stay JS-side —
//! see `js_only` in `rust-anything.json`. The stubs below exist only so the
//! generated bindings compile; callers must not reach them (the JS wrapper
//! keeps the original handlers for these exports).
//!
//! `rust-anything record` cannot import this module: `next/server` is
//! unresolvable under plain Node (ERR_MODULE_NOT_FOUND), so no cases can be
//! recorded and `gate` cannot pass. That is expected for route-glue units.

#![forbid(unsafe_code)]



/// Port of `buildModelsList` (`src/app/api/v1/models/route.js:330`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn build_models_list(
    kind_filter: Vec<String>,
    options: Option<serde_json::Value>,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&kind_filter, &options, &stdout);
    unimplemented!("port `buildModelsList` from src/app/api/v1/models/route.js")
}
/// Port of `OPTIONS` (`src/app/api/v1/models/route.js:663`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/models/route.js")
}
/// Port of `GET` (`src/app/api/v1/models/route.js:677`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `GET` from src/app/api/v1/models/route.js")
}
