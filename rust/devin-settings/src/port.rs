//! Pure helper ported from
//! `src/app/api/cli-tools/devin-settings/route.js`
//! (`candidateDevinPaths`, mirrors the executor's `resolveDevinBin`);
//! GET/POST/DELETE handlers (exec/fs IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::path::{Path, PathBuf};

/// `candidateDevinPaths()` (`route.js:14`): platform/env-conditional
/// candidate install locations, in JS order. `home` and `platform`
/// are parameters so the helper stays pure; `local_app_data` is the
/// `LOCALAPPDATA` fallback (`home/AppData/Local`) when unset.
pub fn candidate_devin_paths(home: &Path, is_windows: bool, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    let local_app_data = local_app_data
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home.join("AppData").join("Local"));
    let j = |parts: &[&str]| parts.iter().fold(PathBuf::new(), |acc, p| acc.join(p));
    if is_windows {
        vec![
            j(&[local_app_data.to_str().unwrap_or_default(), "devin", "cli", "bin", "devin.exe"]),
            home.join(".local").join("bin").join("devin.exe"),
            home.join("scoop").join("shims").join("devin.exe"),
            j(&[local_app_data.to_str().unwrap_or_default(), "Programs", "devin", "devin.exe"]),
        ]
    } else {
        vec![
            home.join(".local").join("share").join("devin").join("bin").join("devin"),
            home.join(".devin").join("bin").join("devin"),
            home.join(".local").join("bin").join("devin"),
            PathBuf::from("/opt/homebrew/bin/devin"),
            PathBuf::from("/usr/local/bin/devin"),
            PathBuf::from("/usr/bin/devin"),
        ]
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (exec/fs IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (exec/fs IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
