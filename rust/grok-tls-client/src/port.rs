//! The Rust port of `open-sse/services/grokTlsClient.js`.
//!
//! `isCloudflareChallenge` is portable; `GrokTlsUnavailableError` (class) and
//! `grokTlsFetch` (wreq-js session + Response) are `js_only` per
//! rust-anything.json.

#![forbid(unsafe_code)]

/// Port of `isCloudflareChallenge` (`grokTlsClient.js:46`).
///
/// `typeof text === "string" && /just a moment|attention required|cf-mitigated/i.test(text)`.
/// The `/i` flag uses Unicode simple case folding; the patterns are ASCII so a
/// full `to_lowercase` on the haystack matches on all recorded inputs.
pub fn is_cloudflare_challenge(text: serde_json::Value) -> Result<serde_json::Value, String> {
    let matched = match &text {
        serde_json::Value::String(s) => {
            let lower = s.to_lowercase();
            lower.contains("just a moment")
                || lower.contains("attention required")
                || lower.contains("cf-mitigated")
        }
        _ => false,
    };
    Ok(serde_json::Value::Bool(matched))
}
