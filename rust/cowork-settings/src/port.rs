//! The Rust port of `src/app/api/cli-tools/cowork-settings/`.
//!
//! `GET`, `POST` and `DELETE` stay JS-side (`js_only` in
//! rust-anything.json): they do `fs/promises` + `os` + `crypto`/
//! `getConsistentMachineId` IO on Claude Desktop config dirs
//! (`getCandidateRoots`/`getAppInstallPaths`/`readJson`/`writeSkipApprovals`),
//! parse `request.json()` bodies and return `NextResponse.json`. The
//! bindings below exist only so the generated `lib.rs` compiles; they
//! return `Err` and are never the source of truth — `enable` rewires the
//! JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/cli-tools/cowork-settings/route.js:244`).
///
/// `js_only`: Next.js route handler — install-dir probes + JSONC config
/// reads + `NextResponse.json`; IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET is a Next.js route handler (fs probes + config reads + NextResponse), stays JS-side".to_string())
}

/// Port of `POST` (`src/app/api/cli-tools/cowork-settings/route.js:311`).
///
/// `js_only`: Next.js route handler — request body + config writes +
/// machine-id CLI token + `NextResponse.json`; IO-bound.
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: POST is a Next.js route handler (fs writes + machineId token + NextResponse), stays JS-side".to_string())
}

/// Port of `DELETE` (`src/app/api/cli-tools/cowork-settings/route.js:371`).
///
/// `js_only`: Next.js route handler — config reset writes +
/// `NextResponse.json`; IO-bound.
pub async fn delete() -> Result<serde_json::Value, String> {
    Err("js_only: DELETE is a Next.js route handler (fs config reset + NextResponse), stays JS-side".to_string())
}
