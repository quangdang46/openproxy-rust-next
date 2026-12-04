//! `sanitizeHeaders` — strips credential-bearing headers before a
//! request detail is persisted (`src/lib/db/repos/requestDetailsRepo.js:61`).
//!
//! Real-Rust port migrated off the rust-anything JS-semantics scaffold
//! (hand-scaffolded on the `web-login-config` skeleton; see
//! `recorded-from.json`). Reference behavior: the JS original at
//! `js/9router/src/lib/db/repos/requestDetailsRepo.js`.
//!
//! Semantics (see `src/port.rs` for the full contract):
//! - Falsy or non-`object` `typeof` input → `{}`.
//! - `{ ...headers }` copies own enumerable string-keyed properties;
//!   the recorder's single-key wire markers (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$bigint":…}`, `{"$utf16":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`, `{"$bytes":…}`, `{"$buffer":…}`,
//!   `{"$function":…}`) are interpreted the way the JS decoder revives
//!   them — Dates/Maps/Sets/functions yield `{}`, `Uint8Array`/`Buffer`
//!   spread to index props.
//! - Any key whose `toLowerCase()` contains `authorization`, `x-api-key`,
//!   `cookie`, `token` or `api-key` is deleted (substring match —
//!   `x-api-key-extra`, `Api-Key`, `TOKENIZE`, `CsRf-ToKeN` all hit).
//! - Result key order is JS canonical: array-index keys ascending, then
//!   remaining string keys in insertion order.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (33 cases) through
//! [`sanitize_headers`]; `tests/unit.rs` covers the domain semantics by
//! hand.
//!
//! ## Transition artifacts
//!
//! `src/napi.rs` + `index.cjs` are the rust-anything NAPI bridge,
//! compiled only under the non-default `napi-compat` feature so the JS
//! side keeps working during the JS→Rust transition.
//! `src/{js,utf16,wire,port}.rs` are pure Rust and ARE the
//! implementation — they stay compiled unconditionally. Sunset: delete
//! the feature, `src/napi.rs` and `index.cjs` once the JS caller is
//! retired — see the feature comment in `Cargo.toml`.
//!
//! The crate cannot carry `#![forbid(unsafe_code)]`: `src/napi.rs` +
//! `src/wire.rs` retain the scaffold's `unsafe` buffer access under
//! `napi-compat`. `src/{js,utf16,port}.rs` keep their own module-level
//! `#![forbid(unsafe_code)]`.

pub mod js;
pub mod port;
pub mod utf16;
pub mod wire;

#[cfg(feature = "napi-compat")]
mod napi;

pub use port::sanitize_headers;
