//! The Rust port of `src/app/api/cli-tools/pi-settings/`.
//!
//! `GET`/`POST`/`DELETE` all stay JS-side (`js_only` in
//! rust-anything.json): they are Next.js route handlers doing
//! `child_process.exec` (`which/where pi`), `fs` reads/writes of
//! `~/.pi/agent/models.json` / `~/.pi/models.json`, `resolveCliApiKey`
//! lookups and `NextResponse` construction — all IO-bound. The pure
//! helpers (`has9RouterConfig`, `cap`, `withDefaults`) are
//! module-private, not exports.
//!
//! `record` cannot execute the original: `route.js` imports
//! `next/server`; `next/server` is not resolvable by plain Node
//! (Next 16 dropped that export-map entry), so the module cannot be
//! imported outside the Next bundler.

#![forbid(unsafe_code)]




/// Port of `GET` (`src/app/api/cli-tools/pi-settings/route.js:77`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/cli-tools/pi-settings/route.js")
}
/// Port of `POST` (`src/app/api/cli-tools/pi-settings/route.js:102`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/cli-tools/pi-settings/route.js")
}
/// Port of `DELETE` (`src/app/api/cli-tools/pi-settings/route.js:188`).
pub async fn delete() -> Result<serde_json::Value, String> {
    unimplemented!("port `DELETE` from src/app/api/cli-tools/pi-settings/route.js")
}
