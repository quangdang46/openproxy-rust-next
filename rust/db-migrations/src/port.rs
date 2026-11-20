//! The Rust port of `src/lib/db/migrations/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `latestVersion` (`src/lib/db/migrations/index.js:8`).
const MIGRATIONS: &[(u32, &str)] = &[(1, "initial")];

pub fn latest_version() -> Result<serde_json::Value, String> {
    let mut sorted = MIGRATIONS.to_vec();
    sorted.sort_by_key(|m| m.0);
    Ok(serde_json::json!(sorted.last().map(|m| m.0).unwrap_or(0)))
}
