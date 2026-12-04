//! Shared constants helpers — pure functions ported from
//! `src/shared/constants/` (`cliTools.js`, `coworkPlugins.js`,
//! `keyAccess.js`, `models.js`, `providers.js`, `skills.js`).
//!
//! Real-Rust port migrated off the rust-anything JS-semantics scaffold.
//! The module's exported *data* (COLORS, CLI_TOOLS, MITM_TOOLS, SKILLS,
//! provider maps derived from the open-sse registry, …) is assembled at
//! import time and stays JS-side — it is not function exports.
//!
//! Typed API surface (subset of the scaffold's `port.rs` exports):
//! - `is_stt_transport`, `is_openai_compatible_provider`,
//!   `is_anthropic_compatible_provider`, `is_custom_embedding_provider`
//!   — string predicate helpers.
//! - `key_access_denied_message`, `get_skill_raw_url`,
//!   `get_skill_blob_url` — string formatting helpers.
//! - `get_model_kind` — `m?.kind || m?.type || fallback` over JSON.
//!
//! Still JS-side (not yet typed — they need the js_only data tables or
//! a richer Value pipeline): `isValidModel`, `getProviderByAlias`,
//! `resolveProviderId`, `getProviderAlias`, `getProvidersByKind`,
//! `getProviderModelsForMapping`, `buildManagedMcpServers`.
//!
//! API boundary: string arguments are the already-`ToString`'d JS
//! values. Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (212 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Non-string JS inputs.** `isSttTransport(5)` → `false`,
//!   `keyAccessDeniedMessage({})` → `"[object Object]"` etc. rely on
//!   `ToString`/`typeof` coercion; the typed API takes `&str` and
//!   callers stringify.
//! - **`get_model_kind` wire markers.** The scaffold treats single-key
//!   marker objects (`{"$num":…}`, `{"$utf16":…}`, `{"$undefined":…}`)
//!   as JS primitives; the typed API sees plain JSON objects. For
//!   `kind`/`type` reads the results coincide (markers never carry
//!   those keys), but a marker *value* under `kind` would be truthy
//!   here vs. its JS primitive coercion in the scaffold.
//! - **`Object.prototype` member keys** and exotic JS values are
//!   unrepresentable.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::Value;

// ---- JS-trim (WhiteSpace + LineTerminator incl. U+FEFF) ----------------------

/// `String.prototype.trim()` whitespace set on `char`s: JS WhiteSpace +
/// LineTerminator, including U+FEFF which Rust's `char::is_whitespace`
/// does not cover.
fn is_js_trim_char(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_trim_char)
}

// ---- JS truthiness over plain JSON -------------------------------------------

/// JS truthiness for plain JSON values (no wire markers — see
/// divergences). Objects/arrays are always truthy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `v[key]` on plain JSON: only objects carry properties.
fn get_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?.get(key)
}

// ---- typed API ----------------------------------------------------------------

/// Port of `isSttTransport` (`src/shared/constants/models.js:64`).
///
/// `STT_TRANSPORT_META` has exactly one key: `"gemini-live"`. The JS
/// original trims the (string) argument with `String.prototype.trim()`
/// before the lookup; non-strings yield `false` — unrepresentable in
/// `&str`.
pub fn is_stt_transport(transport: &str) -> bool {
    js_trim(transport) == "gemini-live"
}

/// Port of `isOpenAICompatibleProvider`
/// (`src/shared/constants/providers.js:91`). Case-sensitive prefix
/// check on `"openai-compatible-"`.
pub fn is_openai_compatible_provider(provider_id: &str) -> bool {
    provider_id.starts_with("openai-compatible-")
}

/// Port of `isAnthropicCompatibleProvider`
/// (`src/shared/constants/providers.js:95`). Case-sensitive prefix
/// check on `"anthropic-compatible-"`.
pub fn is_anthropic_compatible_provider(provider_id: &str) -> bool {
    provider_id.starts_with("anthropic-compatible-")
}

/// Port of `isCustomEmbeddingProvider`
/// (`src/shared/constants/providers.js:99`). Case-sensitive prefix
/// check on `"custom-embedding-"`.
pub fn is_custom_embedding_provider(provider_id: &str) -> bool {
    provider_id.starts_with("custom-embedding-")
}

/// Port of `keyAccessDeniedMessage` (`src/shared/constants/keyAccess.js:22`).
///
/// Client-facing 403 message naming only what the client sent. The JS
/// original applies `ToString` to `requested`; the typed API takes the
/// already-stringified value.
pub fn key_access_denied_message(requested: &str) -> String {
    format!("This API key is not allowed to use model \"{requested}\"")
}

/// Port of `getSkillRawUrl` (`src/shared/constants/skills.js:72`).
pub fn get_skill_raw_url(id: &str) -> String {
    format!(
        "https://raw.githubusercontent.com/decolua/9router/refs/heads/master/skills/{id}/SKILL.md"
    )
}

/// Port of `getSkillBlobUrl` (`src/shared/constants/skills.js:76`).
pub fn get_skill_blob_url(id: &str) -> String {
    format!(
        "https://github.com/decolua/9router/blob/master/skills/{id}/SKILL.md"
    )
}

/// Port of `getModelKind` (`src/shared/constants/models.js:40`).
///
/// `m?.kind || m?.type || fallback` — both reads are optional-chained,
/// so a nullish `m` yields `fallback` (the JS default is `null`).
/// `m` and `fallback` are plain JSON; see divergences for wire markers.
pub fn get_model_kind(model: &Value, fallback: Value) -> Value {
    if model.is_null() {
        return fallback;
    }
    if let Some(kind) = get_prop(model, "kind")
        && js_truthy(kind)
    {
        return kind.clone();
    }
    if let Some(ty) = get_prop(model, "type")
        && js_truthy(ty)
    {
        return ty.clone();
    }
    fallback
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
