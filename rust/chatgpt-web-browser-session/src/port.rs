//! The Rust port of `open-sse/executors/chatgpt-web/browserSession.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `parseChatGptWebDirectConversation` (`open-sse/executors/chatgpt-web/browserSession.js:91`).
pub fn parse_chat_gpt_web_direct_conversation(
    sse_text: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &sse_text;
    unimplemented!(
        "port `parseChatGptWebDirectConversation` from open-sse/executors/chatgpt-web/browserSession.js"
    )
}
