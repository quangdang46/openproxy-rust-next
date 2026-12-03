//! The Rust port — every export is `js_only`.
//!
//! `OPTIONS`/`GET` stay JS-side (`js_only` in `rust-anything.json`): route handlers returning `Response`/`Response.json` — recordings capture `{}` per ADR-0003, so status/headers/body are unverifiable; the model list derives from the `PROVIDER_MODELS` JS constant.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1beta/models/route.js:6`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1beta/models/route.js")
}
/// Port of `GET` (`src/app/api/v1beta/models/route.js:20`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `GET` from src/app/api/v1beta/models/route.js")
}
