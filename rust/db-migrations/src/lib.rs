//! Schema-migration registry — `latest_version`.
//!
//! Real-Rust port of the `latestVersion` export of 9router
//! `src/lib/db/migrations/index.js`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the JS wrapper at
//! `js/9router/src/lib/db/migrations/index.js`.
//!
//! Semantics: `latestVersion()` returns the highest registered migration
//! `version` (`0` when the registry is empty). The JS registry sorts
//! `MIGRATIONS` by version ascending and takes the last entry; taking the
//! numeric maximum is equivalent.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (1 case) through [`latest_version`].
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Partial module.** The JS `MIGRATIONS` entries also carry an
//!   `up(db)` migration function; that half of the module is not ported
//!   (the db layer stays JS). [`MIGRATIONS`] here exposes only the
//!   version/name metadata the ported function reads.
//! - **Return type.** JS returns a JSON number; the typed API returns
//!   `u32`. Versions are small positive integers in practice.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/src/lib/db/migrations/index.js`
//! keep working during the JS→Rust transition. They contain the
//! JS-semantics engine (`js_typeof`/`js_truthy`/marker objects) and are
//! slated for deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition module
// (src/napi.rs) retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

/// One registered schema migration.
///
/// Mirrors `{ version, name }` of the JS `MIGRATIONS` entries; the JS-only
/// `up(db)` function is intentionally not represented (see crate docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    /// Monotonic schema version. Versions MUST be unique and increasing.
    pub version: u32,
    /// Human-readable migration name.
    pub name: &'static str,
}

/// Registered migrations — mirrors `MIGRATIONS` in
/// `js/9router/src/lib/db/migrations/index.js` (which is `[m001]` sorted by
/// version). Kept sorted by `version` ascending.
pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "initial",
}];

/// Highest registered migration version (`0` when empty).
///
/// Port of `latestVersion` (`src/lib/db/migrations/index.js:8` in 9router,
/// reached through the Rust bridge).
pub fn latest_version() -> u32 {
    MIGRATIONS.iter().map(|m| m.version).max().unwrap_or(0)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
