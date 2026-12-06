//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound GET/POST/DELETE handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use std::path::{Path, PathBuf};

/// `candidateDevinPaths()` (`route.js:14`).
pub fn candidate_devin_paths(home: &Path, is_windows: bool, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    port::candidate_devin_paths(home, is_windows, local_app_data)
}
