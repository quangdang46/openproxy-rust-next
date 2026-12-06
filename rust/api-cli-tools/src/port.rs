//! Pure half of `resolveCliApiKey`
//! (`src/app/api/cli-tools/resolveApiKey.js:25`): the
//! caller-key branch. The DB fallback (`getApiKeys`) stays JS.

#![forbid(unsafe_code)]

/// `resolveCliApiKey` caller branch: a non-blank key other than
/// the `"sk_9router"` placeholder wins (trimmed); otherwise the
/// JS side falls back to the first active dashboard key.
pub fn caller_key(caller_key: Option<&str>) -> Option<String> {
    let k = caller_key?;
    let trimmed = k.trim();
    if !trimmed.is_empty() && trimmed != "sk_9router" {
        Some(trimmed.to_string())
    } else {
        None
    }
}
