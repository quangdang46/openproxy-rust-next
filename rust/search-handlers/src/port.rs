//! The Rust port of `open-sse/handlers/search/`.
//!
//! Ported: `parseDomainFilter`, `toPageNumber`, `normalizeSearchResponse`
//! (all 14 provider normalizers in `port/normalizers.rs`). `new Date()` reads
//! the pinned clock via `port/pinned.rs` (`record --pin-clock`).
//!
//! js_only (see rust-anything.json): `getProviderSetting`, `resolveBaseUrl`,
//! `buildSearchRequest` (typed params the bridge cannot see through),
//! `handleChatSearch`, `handleSearchCore` (fetch/AbortController/Response IO).

#![forbid(unsafe_code)]

mod normalizers;
mod pinned;

use serde_json::Value;

/// Port of `parseDomainFilter` (`open-sse/handlers/search/callers.js:41`).
///
/// `domainFilter?.length` falsy → `{includes:[],excludes:[]}`; elements are
/// strings (the binding types them `Vec<String>`). `d.slice(1)` on a "-"
/// prefixed string is always a UTF-8 boundary ('-' is one byte).
pub fn parse_domain_filter(domain_filter: Option<Vec<String>>) -> Result<Value, String> {
    let empty = || serde_json::json!({ "includes": [], "excludes": [] });
    let Some(list) = domain_filter else {
        return Ok(empty());
    };
    if list.is_empty() {
        return Ok(empty());
    }
    let includes: Vec<&str> = list
        .iter()
        .filter(|d| !d.starts_with('-'))
        .map(|d| d.as_str())
        .collect();
    let excludes: Vec<&str> = list
        .iter()
        .filter(|d| d.starts_with('-'))
        .map(|d| &d[1..])
        .collect();
    Ok(serde_json::json!({ "includes": includes, "excludes": excludes }))
}

/// Port of `toPageNumber` (`open-sse/handlers/search/callers.js:102`).
///
/// `typeof offset !== "number"` → the binding's `Option<f64>` covers
/// number|undefined. NaN passes `offset <= 0` as false (IEEE), so it flows
/// into `Math.floor(NaN / maxResults) + 1` = NaN, returned as `Some(NaN)`.
pub fn to_page_number(offset: Option<f64>, max_results: f64) -> Result<Option<f64>, String> {
    let Some(o) = offset else {
        return Ok(None);
    };
    if o <= 0.0 || max_results <= 0.0 {
        return Ok(None);
    }
    Ok(Some((o / max_results).floor() + 1.0))
}

/// Port of `handleChatSearch` (`open-sse/handlers/search/chatSearch.js:430`)
/// — js_only: fetch() upstream call + AbortController timer + Date.now().
pub async fn handle_chat_search(_arg0: Value) -> Result<Value, String> {
    Err("js_only: fetch + AbortController + timers".into())
}

/// Port of `handleSearchCore` (`open-sse/handlers/search/index.js:159`)
/// — js_only: fetchPublic() + Response objects + timers.
pub async fn handle_search_core(_arg0: Value) -> Result<Value, String> {
    Err("js_only: fetchPublic + Response + timers".into())
}

/// Port of `normalizeSearchResponse` (`open-sse/handlers/search/normalizers.js:319`).
pub fn normalize_search_response(
    provider_id: Value,
    data: Value,
    query: Value,
    search_type: Value,
) -> Result<Value, String> {
    normalizers::normalize_search_response_impl(&provider_id, &data, &query, &search_type)
}
