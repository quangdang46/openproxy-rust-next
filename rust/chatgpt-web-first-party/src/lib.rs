//! Typed API for `open-sse/executors/chatgpt-web/firstParty.js` — the
//! ChatGPT Web first-party module contract scanner, asset-candidate
//! filters, bridge-load-failure describer, and direct-model resolver.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) the typed API delegates
//!   to — see `docs/migration/real-crate-migration.md` §6a / the
//!   `web-tools` precedent.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md
//!   directive 4).
//!
//! # JS semantics preserved by `port`
//!
//! The original operates on raw JS values: `source.match` /
//! `signals.length` / `signals.find` property-access TypeErrors,
//! `js_to_string` coercion of non-string args, iterable protocols
//! (strings iterate code points, `$map`/`$set`/`$bytes` markers),
//! SameValueZero dedupe, and `new URL` resolution. The typed API
//! below takes Rust types for the supported paths; the full
//! JS-value semantics remain in [`port`].

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `parseChatGptWebFirstPartyModuleContract` — scans a first-party
/// module's source text for the five contract regexes
/// (`finalizeRequirements`, `proofManager`, `turnstileManager`,
/// `requestClient`, `buildSentinelHeaders`) and resolves each local
/// binding to its exported name. Returns the contract object
/// `{finalizeRequirements, proofManager, turnstileManager,
/// requestClient, buildSentinelHeaders}`.
///
/// Errors carry the JS text verbatim (`Error: ChatGPT Web first-party
/// module contract was not found`, `... exports were not found`).
/// The typed API takes `&str`; non-string `source` TypeErrors stay in
/// [`port::parse_chat_gpt_web_first_party_module_contract`].
pub fn parse_module_contract(source: &str) -> Result<Value, String> {
    port::parse_chat_gpt_web_first_party_module_contract(Value::String(source.to_string()))
}

/// `collectChatGptWebFirstPartyAssetCandidates` over typed URL lists:
/// concatenates `resource_urls` then `module_preload_urls`,
/// SameValueZero-dedupes, and keeps only `https://chatgpt.com` asset
/// URLs (same path rules as the JS original).
///
/// The JS original accepts any iterable (strings iterate code
/// points); the typed API covers the array-of-strings path — other
/// iterable shapes stay in
/// [`port::collect_chat_gpt_web_first_party_asset_candidates`].
pub fn collect_asset_candidates(
    resource_urls: &[String],
    module_preload_urls: &[String],
) -> Vec<String> {
    let to_values = |items: &[String]| {
        Value::Array(items.iter().map(|s| Value::String(s.clone())).collect())
    };
    port::collect_chat_gpt_web_first_party_asset_candidates(
        to_values(resource_urls),
        to_values(module_preload_urls),
    )
    .ok()
    .and_then(|v| v.as_array().cloned())
    .unwrap_or_default()
    .iter()
    .filter_map(|v| v.as_str().map(str::to_string))
    .collect()
}

/// `extractChatGptWebFirstPartyAssetReferences` — scans `source`
/// (JavaScript module text) for `"./name.js"`/`'./name.js'` literals
/// and resolves each against `parent_asset_url`, keeping only
/// `https://chatgpt.com` asset URLs, de-duplicated in first-seen
/// order. An unparseable parent URL yields an empty list (the JS
/// `new URL` throw is caught per-match).
///
/// The JS original coerces both args via `ToString`; the typed API
/// takes `&str` — non-string coercions stay in
/// [`port::extract_chat_gpt_web_first_party_asset_references`].
pub fn extract_asset_references(source: &str, parent_asset_url: &str) -> Vec<String> {
    port::extract_chat_gpt_web_first_party_asset_references(
        Value::String(source.to_string()),
        Value::String(parent_asset_url.to_string()),
    )
    .ok()
    .and_then(|v| v.as_array().cloned())
    .unwrap_or_default()
    .iter()
    .filter_map(|v| v.as_str().map(str::to_string))
    .collect()
}

/// One captured page signal for [`describe_bridge_load_failure`] —
/// the `{kind, detail}` shape the JS original reads off each entry.
/// `kind` is `"csp"` or `"requestfailed"` (other values rank last);
/// `detail` is emitted verbatim via the JS `String()` coercion — pass
/// an already-stringified detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeSignal {
    pub kind: String,
    pub detail: String,
}

/// `describeBridgeLoadFailure` — builds the diagnostic message for a
/// failed first-party bridge load. Empty input →
/// `"ChatGPT Web first-party bridge module failed to load (no CSP
/// violation, failed request or page error was captured)"`; otherwise
/// the first `csp` signal (else first `requestfailed`, else index 0)
/// is rendered as `"... failed to load: {kind}: {detail}"`.
///
/// The JS original throws TypeErrors for nullish/non-array `signals`
/// (`length`/`find` property access); a Rust slice is always a real
/// array, so those paths stay in
/// [`port::describe_bridge_load_failure`].
pub fn describe_bridge_load_failure(signals: &[BridgeSignal]) -> String {
    let input = Value::Array(
        signals
            .iter()
            .map(|s| {
                serde_json::json!({"kind": s.kind, "detail": s.detail})
            })
            .collect(),
    );
    port::describe_bridge_load_failure(input)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// `directModel` — resolves a chat `selection` spec to the upstream
/// model + reason. `selection` is a JSON document (`{kind,
/// thinkEnabled?, modelLabel?, effortIndex?}`); the JS original's
/// property-access semantics on missing/non-object selections stay
/// in [`port::direct_model`].
pub fn direct_model(selection: &Value) -> Result<Value, String> {
    port::direct_model(selection.clone())
}
