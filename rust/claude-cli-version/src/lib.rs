//! Typed API for `open-sse/utils/claudeCliVersion.js` — the pinned/latest
//! Claude CLI version resolver.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) and owns the module state
//!   `get_claude_cli_version` reads — see
//!   `docs/migration/real-crate-migration.md` §6a / the `web-tools`
//!   precedent.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes / module-state caveat
//!
//! The JS module keeps `fallback`, `current`, `nextCheckAt` and `inflight`
//! as module state mutated by `setClaudeCliFallback` and the async
//! `ensureClaudeCliVersion`/`lookup` fetch path — all `js_only` (they
//! stay JS). The port mirrors `fallback`/`current` in a `Mutex`, but
//! nothing in Rust writes them yet: `current` stays `None`, so
//! [`get_claude_cli_version`] observes exactly what the original returns
//! before its first successful lookup. **Caveat (documented in the
//! status fragment):** enabling this export while the JS-side mutators
//! remain JS splits the state — the Rust `current` never sees JS-side
//! lookup results. Migrating the mutators is required before this can be
//! the single source of truth.
//!
//! `pinned` is computed once at module load in the original from
//! `process.env.CLAUDE_CLI_VERSION`; the port reads it lazily on first
//! call — the only divergence is an env change between module load and
//! first call.

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// JS default for the mutable `fallback` (`"2.1.322"` in the original —
/// raised by `setClaudeCliFallback`, which stays JS-side).
pub const DEFAULT_CLAUDE_CLI_FALLBACK: &str = "2.1.322";

/// `VERSION_RE = /^\d+\.\d+\.\d+$/` — exactly three dot-separated
/// non-empty all-digit parts.
pub fn is_claude_cli_version(value: &str) -> bool {
    let mut parts = value.split('.');
    let mut count = 0;
    for part in parts.by_ref() {
        count += 1;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
    }
    count == 3
}

/// `cmp(a, b)` — numeric compare of the three dot-separated version
/// parts. Returns `-1`, `0` or `1`. Non-`x.y.z` inputs compare part-wise
/// with missing/non-numeric parts as `NaN` (which never equals, so the
/// first differing position decides) — matching the original, which only
/// calls this on `is_version`-validated strings.
pub fn compare_claude_cli_versions(a: &str, b: &str) -> i8 {
    let pa: Vec<f64> = a.split('.').map(|p| p.parse().unwrap_or(f64::NAN)).collect();
    let pb: Vec<f64> = b.split('.').map(|p| p.parse().unwrap_or(f64::NAN)).collect();
    for i in 0..3 {
        let (x, y) = (
            pa.get(i).copied().unwrap_or(f64::NAN),
            pb.get(i).copied().unwrap_or(f64::NAN),
        );
        if x != y {
            return if x < y { -1 } else { 1 };
        }
    }
    0
}

/// The `CLAUDE_CLI_VERSION` env pin, when set to a valid `x.y.z` version.
/// Read lazily once (the original computes `pinned` at module load).
pub fn pinned_claude_cli_version() -> Option<String> {
    port::PINNED.clone()
}

/// `getClaudeCliVersion()` — the effective Claude CLI version string:
/// the env pin when set, else `max(current, fallback)` where `current`
/// is the last JS-side lookup result (always `None` until the JS
/// mutators migrate — see the module-state caveat above) and `fallback`
/// defaults to [`DEFAULT_CLAUDE_CLI_FALLBACK`].
pub fn get_claude_cli_version() -> String {
    port::get_claude_cli_version()
        .ok()
        .map(|v| {
            crate::js::string_units(&v)
                .map(|u| String::from_utf16_lossy(&u))
                .unwrap_or_default()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_CLAUDE_CLI_FALLBACK.to_string())
}
