//! The Rust port of `src/app/api/cli-tools/`.
//!
//! `resolveCliApiKey` stays JS-side (`js_only` in rust-anything.json`): it
//! falls back to `getApiKeys()` (SQLite read) when the caller sends no key —
//! DB IO cannot cross the bridge. The binding below exists only so the
//! generated `lib.rs` compiles; `index.cjs` re-exports the JS original.

#![forbid(unsafe_code)]


/// Port of `resolveCliApiKey` (`src/app/api/cli-tools/resolveApiKey.js:25`).
pub async fn resolve_cli_api_key(caller_key: Option<String>) -> Result<String, String> {
    let _ = &caller_key;
    unimplemented!("port `resolveCliApiKey` from src/app/api/cli-tools/resolveApiKey.js")
}
