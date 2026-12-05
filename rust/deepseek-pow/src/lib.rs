//! DeepSeek proof-of-work — `findDeepSeekPowNonce` / `solveDeepSeekPow`.
//!
//! Real-Rust port of `open-sse/lib/deepseek-pow-hash.js` and
//! `open-sse/lib/deepseek-pow.js`, migrated off the rust-anything
//! JS-semantics scaffold.
//!
//! - [`find_deep_seek_pow_nonce`] — brute-force a nonce (starting at
//!   0) whose `SHA3-256(prefix ‖ nonce)` digest matches the 32 target
//!   bytes parsed from `challenge` (each byte =
//!   `parseInt(challenge.slice(i*2, i*2+2), 16)` → `ToUint8`), up to
//!   `difficulty` iterations; returns the nonce or `-1`.
//! - [`solve_deep_seek_pow`] — validates
//!   `(algorithm, challenge, salt, difficulty, expire_at)` in source
//!   order, builds `prefix = "{salt}_{expireAt}_"`, lowercases the
//!   challenge hex, and runs the same PoW core.
//!
//! Both take `serde_json::Value` args (the JS functions accept any
//! value and coerce/throw per JS semantics — the port reproduces the
//! `TypeError`s and `Error`s as `Err(String)`s carrying the JS
//! message). Wire-marker objects (`$undefined`, `$utf16`, `$num`,
//! `$bigint`, …) are honored by the port exactly like plain JSON.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (431 cases — mostly the
//! validation-error paths plus small-difficulty solves);
//! `tests/unit.rs` covers a real solve end-to-end.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Errors are `String`s** with the JS message (`"TypeError: …"`
//!   prefix kept where the source throws a TypeError; plain
//!   `Error` messages otherwise).
//! - **`js_to_string`/`js_to_number` coercions** cover the JSON +
//!   wire-marker domain; exotic JS objects (Map/Set with custom
//!   toString, proxies) are unrepresentable.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + `js-bridge`)
//! and graduated to the implementation. `src/wire.rs` +
//! `src/napi.rs` are the rust-anything N-API/binary-wire transition
//! glue, compiled only under the non-default `napi-compat` feature so
//! `index.cjs` / the JS callers keep working during the JS→Rust
//! transition. They are slated for deletion — see the feature comment
//! in `Cargo.toml`.

// The real API above is `unsafe`-free and the scaffold port carries
// `#![forbid(unsafe_code)]`; only `src/wire.rs`/`src/napi.rs` retain
// the scaffold's `unsafe` buffer access under `napi-compat`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `findDeepSeekPowNonce(prefix, challenge, difficulty)`.
///
/// Returns the nonce as a `Value` (JS number semantics — integral
/// results serialize as plain JSON numbers).
pub fn find_deep_seek_pow_nonce(
    prefix: &Value,
    challenge: &Value,
    difficulty: &Value,
) -> Result<Value, String> {
    port::find_deep_seek_pow_nonce(prefix.clone(), challenge.clone(), difficulty.clone())
}

/// `solveDeepSeekPow(algorithm, challenge, salt, difficulty, expire_at)`.
pub fn solve_deep_seek_pow(
    algorithm: &Value,
    challenge: &Value,
    salt: &Value,
    difficulty: &Value,
    expire_at: &Value,
) -> Result<Value, String> {
    port::solve_deep_seek_pow(
        algorithm.clone(),
        challenge.clone(),
        salt.clone(),
        difficulty.clone(),
        expire_at.clone(),
    )
}
