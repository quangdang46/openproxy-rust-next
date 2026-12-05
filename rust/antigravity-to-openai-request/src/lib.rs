//! `antigravityToOpenAIRequest` — Antigravity (`{ request: { contents,
//! systemInstruction, tools, generationConfig, … } }`) → OpenAI chat
//! request body.
//!
//! Real-Rust port of 9router
//! `open-sse/translator/request/antigravity-to-openai.js`, migrated off
//! the rust-anything JS-semantics scaffold. Reference behavior: the JS
//! original at
//! `js/9router/open-sse/translator/request/.antigravity-to-openai.orig.js`
//! (the preserved oracle; `antigravity-to-openai.js` wraps it).
//!
//! Boundary types: `model`, `body` and `stream` are
//! `serde_json::Value` because the JS original accepts arbitrary parsed
//! JSON and applies full JS coercion (`body.request || body`, truthiness,
//! `?.`, `String()`/`Number()` conversions, schema normalization).
//! `src/port.rs` reproduces that engine, including the recorder's
//! single-key wire markers (`{"$undefined":…}`, `{"$num":…}`,
//! `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`, `{"$set":…}`,
//! `{"$bigint":…}`, `{"$date":…}`, `{"$buffer":…}`), so recorded cases
//! replay verbatim — see `tests/recorded.rs`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (211 cases) through
//! [`antigravity_to_openai_request`]; `tests/unit.rs` covers the domain
//! semantics by hand.
//!
//! ## Transition artifacts
//!
//! `src/napi.rs` + `index.cjs` are the rust-anything NAPI bridge,
//! compiled only under the non-default `napi-compat` feature so
//! `js/9router/.../antigravity-to-openai.js` keeps working during the
//! JS→Rust transition. `src/{js,utf16,wire,port}.rs` are pure Rust and
//! ARE the implementation — they stay compiled unconditionally (the
//! port engine interprets the wire markers itself). Sunset: delete the
//! feature, `src/napi.rs` and `index.cjs` once the JS wrapper is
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

pub use port::antigravity_to_openai_request;
