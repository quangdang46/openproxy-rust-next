//! Search handlers — real-Rust port of the pure exports of
//! `open-sse/handlers/search/`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the JS wrappers under
//! `js/9router/open-sse/handlers/search/`.
//!
//! Ported:
//! - [`parse_domain_filter`] — split a domain filter list into
//!   `includes`/`excludes` (`-` prefix).
//! - [`to_page_number`] — `offset`/`maxResults` → 1-based page number
//!   (`None` ≡ JS `undefined`).
//! - [`normalize_search_response`] — provider payload → the
//!   `{results, totalResults}` shape (all 14 provider normalizers in
//!   `port/normalizers.rs`; `new Date()` reads the pinned clock via
//!   `port/pinned.rs`, `record --pin-clock`).
//!
//! `getProviderSetting`, `resolveBaseUrl`, `buildSearchRequest`,
//! `handleChatSearch`, `handleSearchCore` stay JS-side (`js_only`:
//! fetch/AbortController/Response IO and typed params the bridge
//! cannot see through).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (630 cases) through the typed
//! API; `tests/unit.rs` covers the domain rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`$num`/`$undefined` wire markers are decoded by the replay
//!   harness**, not the API: `to_page_number` takes `Option<f64>` /
//!   `f64`, which *can* express `NaN`, `±Infinity` and `-0.0` — the
//!   recorded markers map onto them exactly. `parse_domain_filter`
//!   takes `Option<Vec<String>>`; a non-array `domainFilter` is
//!   unrepresentable (the JS original would iterate/coerce it).
//! - **`normalize_search_response` keeps `&Value`** (plan §2.3): the
//!   14 provider normalizers consume arbitrary upstream payload
//!   shapes; the output `{results, totalResults}` item shapes vary
//!   per provider.
//! - **`provider_id`/`data`/`query`/`search_type` stay `&Value`** —
//!   arbitrary JSON in the original.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json`, `futures`-free
//! port code, `js-bridge`-free helpers) and graduated to the
//! implementation — the typed API delegates to `port::` directly.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API/binary-wire
//! transition glue, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / the JS wrappers keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;

use serde_json::Value;

/// `{includes, excludes}` — the `parseDomainFilter` result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomainFilter {
    /// Entries without a `-` prefix, order preserved.
    pub includes: Vec<String>,
    /// Entries with the `-` prefix stripped (`d.slice(1)`), order
    /// preserved.
    pub excludes: Vec<String>,
}

/// `parseDomainFilter(domainFilter)` → `{includes, excludes}`.
///
/// Port of `parseDomainFilter`
/// (`open-sse/handlers/search/callers.js:41`). `None` (JS
/// `undefined`/`null`/empty-array-equivalent) and an empty list both
/// yield empty `includes`/`excludes`; `-`-prefixed entries land in
/// `excludes` with the prefix stripped.
pub fn parse_domain_filter(domain_filter: Option<Vec<String>>) -> Result<DomainFilter, String> {
    let out = port::parse_domain_filter(domain_filter)?;
    let includes = out
        .get("includes")
        .and_then(Value::as_array)
        .ok_or_else(|| "parse_domain_filter: missing includes".to_string())?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| "parse_domain_filter: non-string include".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let excludes = out
        .get("excludes")
        .and_then(Value::as_array)
        .ok_or_else(|| "parse_domain_filter: missing excludes".to_string())?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| "parse_domain_filter: non-string exclude".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DomainFilter { includes, excludes })
}

/// `toPageNumber(offset, maxResults)` → `Some(page)` or `None` (JS
/// `undefined`).
///
/// Port of `toPageNumber`
/// (`open-sse/handlers/search/callers.js:102`). `offset` absent or
/// `<= 0`, or `maxResults <= 0` → `None`; `NaN` offset flows through
/// IEEE semantics into `Some(NaN)`, exactly as JS.
pub fn to_page_number(offset: Option<f64>, max_results: f64) -> Result<Option<f64>, String> {
    port::to_page_number(offset, max_results)
}

/// `normalizeSearchResponse(providerId, data, query, searchType)` →
/// the normalized `{results, totalResults}` object.
///
/// Port of `normalizeSearchResponse`
/// (`open-sse/handlers/search/normalizers.js:319`). All four
/// arguments are arbitrary JSON in the original and stay `&Value`
/// here (plan §2.3 — provider payloads have no single typed shape).
pub fn normalize_search_response(
    provider_id: &Value,
    data: &Value,
    query: &Value,
    search_type: &Value,
) -> Result<Value, String> {
    port::normalize_search_response(
        provider_id.clone(),
        data.clone(),
        query.clone(),
        search_type.clone(),
    )
}
