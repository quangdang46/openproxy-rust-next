//! Video-provider adapter dispatch — `getVideoAdapter`.
//!
//! Real-Rust port of 9router `open-sse/handlers/videoProviders/`
//! (`index.js:11` `getVideoAdapter`), migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior:
//! `js/9router/open-sse/handlers/videoProviders/index.js`.
//!
//! Semantics: `ADAPTERS = { openrouter, vertex }` and
//! `getVideoAdapter(provider)` is `ADAPTERS[provider] || null` — a
//! case-sensitive own-key lookup.
//!
//! The adapter objects themselves (`buildRequest`, `transformResponse`)
//! do URL building, JSON parsing and — for vertex — async token
//! refresh; they stay JS-side. The typed API returns which adapter the
//! dispatch selects.
//!
//! API boundary: `provider: &str`. JS coerces the argument with
//! `ToPropertyKey` (arrays join with `,` — `["openrouter"]` →
//! `"openrouter"`; objects → `"[object Object]"` or a `TypeError`); the
//! typed API takes the already-stringified key.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (36 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`provider` must be a string.** Non-string JS inputs are
//!   `ToPropertyKey`-coerced (arrays/objects/numbers); a plain object
//!   with an own `toString` throws `TypeError: Cannot convert object to
//!   primitive value`. Unrepresentable in `&str` — callers stringify.
//! - **`Object.prototype` member keys.** JS `ADAPTERS["__proto__"]`
//!   yields `Object.prototype` (`{}`), `"constructor"`/`"toString"`/
//!   `"valueOf"`/… yield live functions — truthy non-adapter values.
//!   The typed API returns `None` for them (`INTENTIONAL_CHANGE`:
//!   unreachable for real provider ids).
//! - **Wire markers** (`$utf16`, `$num`, `$object`, …) are
//!   unrepresentable in `&str`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

/// The video adapter `getVideoAdapter` selects for a provider id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VideoAdapter {
    /// `"openrouter"` — `buildRequest` only.
    OpenRouter,
    /// `"vertex"` — `buildRequest` + `transformResponse`
    /// (`fromVertexOperation`).
    Vertex,
}

/// Port of `getVideoAdapter` (`open-sse/handlers/videoProviders/index.js:11`).
///
/// Case-sensitive own-key lookup on `ADAPTERS`; returns `None` where the
/// JS original yields `null` (and for `Object.prototype` member keys —
/// see divergences).
pub fn get_video_adapter(provider: &str) -> Option<VideoAdapter> {
    match provider {
        "openrouter" => Some(VideoAdapter::OpenRouter),
        "vertex" => Some(VideoAdapter::Vertex),
        _ => None,
    }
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
