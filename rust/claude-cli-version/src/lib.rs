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
//! # Domain notes / module-state ownership
//!
//! The JS module keeps `fallback`, `current`, `nextCheckAt` and `inflight`
//! as module state. `fallback` and `current` are owned by [`port`]'s
//! `Mutex` — written by [`set_claude_cli_fallback`] and
//! [`set_claude_cli_current`] (the JS `lookup` fetch path calls the latter
//! on success; `ensureClaudeCliVersion`/`applyClaudeCliVersion` stay JS-side
//! adapter code). `nextCheckAt`/`inflight` are pure fetch scheduling and
//! remain JS-side; nothing but `ensureClaudeCliVersion` reads them.
//! [`get_claude_cli_version`] is therefore the single source of truth for
//! the effective version — no state split.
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
/// is the last lookup result recorded via [`set_claude_cli_current`]
/// (`None` before the first successful fetch) and `fallback` defaults to
/// [`DEFAULT_CLAUDE_CLI_FALLBACK`].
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

/// `setClaudeCliFallback(version)` — raises the fallback floor when
/// `version` is a valid `x.y.z` greater than the current fallback
/// (`claudeCliVersion.js:33`). No-op otherwise, like the original.
pub fn set_claude_cli_fallback(version: &str) {
    let _ = port::set_claude_cli_fallback(version);
}

/// `setClaudeCliCurrent(version)` — records the last successful npm
/// lookup result (`current = version` inside `lookup`,
/// `claudeCliVersion.js:50`). Unconditional; the JS fetch path validates
/// `VERSION_RE` before calling.
pub fn set_claude_cli_current(version: &str) {
    let _ = port::set_claude_cli_current(version);
}
