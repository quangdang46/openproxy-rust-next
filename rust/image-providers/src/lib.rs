//! Typed API for `open-sse/handlers/imageProviders/` — provider detection
//! and size→aspect-ratio mapping.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) and owns the provider-id
//!   table the typed API reads — see `docs/migration/real-crate-migration.md`
//!   §6a / the `web-tools` precedent.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! `isImageProvider(provider)` is `provider in ADAPTERS` — the `in`
//! operator coerces its left operand with `ToPropertyKey` AND sees
//! `Object.prototype` members, so `"toString"`/`"constructor"`/`"__proto__"`
//! answer `true`. The typed `&str` API covers the real domain (provider
//! ids are strings); non-string JS inputs are a documented divergence.
//!
//! `sizeToAspectRatio(size)` returns `"1:1"` for any falsy/non-string
//! input and for unrecognized sizes; only four sizes map elsewhere.
//!
//! `js_only` (stay JS): `sleep`, `urlToBase64`, `nowSec`, `getImageAdapter`
//! — timers, fetch IO, clock, and live adapter objects.
//! The 20 provider adapter modules (`openai.js`, `gemini.js`, `*-web.js`,
//! …) are default-exported objects doing network I/O — not function
//! exports.

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// The `ADAPTERS` map's own keys (`open-sse/handlers/imageProviders/
/// index.js`) — every provider id with an image adapter.
pub const IMAGE_PROVIDER_IDS: &[&str] = port::IMAGE_PROVIDER_IDS;

/// `Object.prototype` members the `provider in ADAPTERS` check also sees.
pub const OBJECT_PROTO_KEYS: &[&str] = port::OBJECT_PROTO_KEYS;

/// `isImageProvider(provider)` — `provider in ADAPTERS`.
///
/// `true` for every [`IMAGE_PROVIDER_IDS`] id AND for
/// [`OBJECT_PROTO_KEYS`] members (`"toString"`, `"constructor"`,
/// `"__proto__"`, …), matching JS `in`-operator prototype lookup.
pub fn is_image_provider(provider: &str) -> bool {
    IMAGE_PROVIDER_IDS.contains(&provider) || OBJECT_PROTO_KEYS.contains(&provider)
}

/// `sizeToAspectRatio(size)` — map a pixel size string to an aspect
/// ratio. `None` (JS falsy/absent) and unrecognized sizes → `"1:1"`.
///
/// Recognized: `"1024x1024"`→`"1:1"`, `"1024x1792"`→`"9:16"`,
/// `"1792x1024"`→`"16:9"`, `"1024x1536"`→`"2:3"`, `"1536x1024"`→`"3:2"`.
pub fn size_to_aspect_ratio(size: Option<&str>) -> &'static str {
    match size {
        Some("1024x1792") => "9:16",
        Some("1792x1024") => "16:9",
        Some("1024x1536") => "2:3",
        Some("1536x1024") => "3:2",
        // "1024x1024" and everything else → "1:1".
        _ => "1:1",
    }
}
