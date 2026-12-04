//! Headroom proxy helpers.
//!
//! Real-Rust port of the pure part of 9router `src/lib/headroom/`
//! (`isLoopbackHeadroomUrl`, `detect.js:135`), migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior:
//! `js/9router/src/lib/headroom/detect.js`.
//!
//! Semantics: `try { return LOOPBACK_HOSTS.has(new URL(url).hostname) }
//! catch { return false }` — a WHATWG URL parse plus loopback host-set
//! membership. The `url` crate implements the same URL spec as V8's
//! `new URL()`: scheme required, ASCII tab/newline stripped, IPv4 numbers
//! normalized (`0x7f.1`, `0177.0.0.1`, `127.1`, trailing-dot
//! `127.0.0.1.` all → `127.0.0.1`), domains lowercased/punycoded, IPv6
//! hostnames keep their brackets.
//!
//! Documented divergence (`INTENTIONAL_CHANGE` candidate — see
//! docs/migration/real-crate-migration.md):
//! - **`&str` input.** JS coerces its argument with `String(v)` before
//!   `new URL()`; the typed API takes the already-stringified URL.
//!   Real callers pass URL strings.
//!
//! The remaining `src/lib/headroom/` exports (`findHeadroomBinary`,
//! `startHeadroomProxy`, `getHeadroomStatus`, …) need
//! process/fs/network/timer IO and stay JS-only — see `port.rs`'s module
//! docs and `rust-anything.json`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see the feature comment in
//! `Cargo.toml`.

/// Hosts treated as loopback headroom endpoints
/// (`LOOPBACK_HOSTS` in `detect.js`). Both IPv6 spellings are listed
/// because host serialization differs across URL parsers; the `url`
/// crate returns the bracketed form.
pub const LOOPBACK_HOSTS: [&str; 5] = ["localhost", "127.0.0.1", "::1", "[::1]", "0.0.0.0"];

/// Port of `isLoopbackHeadroomUrl` (`src/lib/headroom/detect.js:135`).
///
/// Returns `true` iff `url` parses as an absolute URL whose hostname is
/// in [`LOOPBACK_HOSTS`]. Unparseable input and cannot-be-a-base URLs
/// (`localhost:8787` parses but has no host) return `false`, matching
/// the JS `try/catch` + `hostname === ""` behavior.
pub fn is_loopback_headroom_url(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    LOOPBACK_HOSTS.contains(&host)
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
