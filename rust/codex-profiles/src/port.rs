//! The Rust port of `src/app/api/cli-tools/codex-profiles/`.
//!
//! `GET`, `POST` and `DELETE` stay JS-side (`js_only` in
//! rust-anything.json): they do `fs/promises` + `os.homedir()` IO on
//! `~/.codex/*.config.toml`, parse `request.json()` bodies and return
//! `NextResponse.json`. The bindings below exist only so the generated
//! `lib.rs` compiles; they return `Err` and are never the source of truth —
//! `enable` rewires the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/cli-tools/codex-profiles/route.js:19`).
///
/// `js_only`: Next.js route handler — `fs.readdir`/`readFile` on
/// `~/.codex` + `NextResponse.json`; IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET is a Next.js route handler (fs/os IO on ~/.codex + NextResponse), stays JS-side".to_string())
}

/// Port of `POST` (`src/app/api/cli-tools/codex-profiles/route.js:60`).
///
/// `js_only`: Next.js route handler — name/model validation + `fs.mkdir`/
/// `writeFile` + `NextResponse.json`; IO-bound.
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: POST is a Next.js route handler (fs write on ~/.codex + NextResponse), stays JS-side".to_string())
}

/// Port of `DELETE` (`src/app/api/cli-tools/codex-profiles/route.js:99`).
///
/// `js_only`: Next.js route handler — `fs.unlink` on `~/.codex` +
/// `NextResponse.json`; IO-bound.
pub async fn delete(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: DELETE is a Next.js route handler (fs unlink on ~/.codex + NextResponse), stays JS-side".to_string())
}
