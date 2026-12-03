//! The Rust port of `src/app/api/oauth/xiaomi-mimo/login/start/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that probes local HTTP proxies with `node:http` CONNECT,
//! performs upstream login hops via `loginUpstreamFetch`, manages the
//! `9r_mimo_login` session cookie and builds a `NextResponse` — all IO-bound.
//! The binding below exists only so the generated `lib.rs` compiles; it is
//! never reached because `index.cjs` re-exports the JS original for
//! js_only exports at enable time.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/oauth/xiaomi-mimo/login/start/route.js:71`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn post(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `POST` from src/app/api/oauth/xiaomi-mimo/login/start/route.js")
}
