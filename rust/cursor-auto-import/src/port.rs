//! The Rust port of `src/app/api/oauth/cursor/auto-import/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that probes the filesystem (`fs.access`, `os.homedir`),
//! spawns `sqlite3`/`which` via `child_process`, reads Cursor's
//! `state.vscdb` through better-sqlite3, and builds a `NextResponse` — all
//! IO-bound. The private helpers (`getCandidatePaths`, `normalize`,
//! `extractTokensVia*`) are not module exports, so they have no bridge
//! surface either. The binding below exists only so the generated `lib.rs`
//! compiles; it is never reached because `index.cjs` re-exports the JS
//! original for js_only exports at enable time.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/oauth/cursor/auto-import/route.js:177`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `GET` from src/app/api/oauth/cursor/auto-import/route.js")
}
