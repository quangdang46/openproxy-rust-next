//! The Rust port of `open-sse/executors/chatgpt-web/firstParty.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `parseChatGptWebFirstPartyModuleContract` (`open-sse/executors/chatgpt-web/firstParty.js:47`).
pub fn parse_chat_gpt_web_first_party_module_contract(
    source: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &source;
    unimplemented!(
        "port `parseChatGptWebFirstPartyModuleContract` from open-sse/executors/chatgpt-web/firstParty.js"
    )
}

/// Port of `collectChatGptWebFirstPartyAssetCandidates` (`open-sse/executors/chatgpt-web/firstParty.js:152`).
pub fn collect_chat_gpt_web_first_party_asset_candidates(
    resource_urls: serde_json::Value,
    module_preload_urls: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&resource_urls, &module_preload_urls);
    unimplemented!(
        "port `collectChatGptWebFirstPartyAssetCandidates` from open-sse/executors/chatgpt-web/firstParty.js"
    )
}

/// Port of `extractChatGptWebFirstPartyAssetReferences` (`open-sse/executors/chatgpt-web/firstParty.js:164`).
pub fn extract_chat_gpt_web_first_party_asset_references(
    source: serde_json::Value,
    parent_asset_url: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&source, &parent_asset_url);
    unimplemented!(
        "port `extractChatGptWebFirstPartyAssetReferences` from open-sse/executors/chatgpt-web/firstParty.js"
    )
}

/// Port of `describeBridgeLoadFailure` (`open-sse/executors/chatgpt-web/firstParty.js:441`).
pub fn describe_bridge_load_failure(
    signals: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &signals;
    unimplemented!(
        "port `describeBridgeLoadFailure` from open-sse/executors/chatgpt-web/firstParty.js"
    )
}

/// Port of `directModel` (`open-sse/executors/chatgpt-web/firstParty.js:520`).
pub fn direct_model(selection: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &selection;
    unimplemented!("port `directModel` from open-sse/executors/chatgpt-web/firstParty.js")
}
