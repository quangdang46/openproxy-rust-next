//! The Rust port of `src/app/api/settings/database/`.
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

/// Port of `GET` (`src/app/api/settings/database/route.js:14`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `GET` from src/app/api/settings/database/route.js")
}
