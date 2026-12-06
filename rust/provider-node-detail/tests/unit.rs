//! Expectations derived from `route.js:33-49` (see port docs):
//! trim; anthropic-compatible strips one trailing `/` then a
//! trailing `/messages`; custom-embedding likewise `/embeddings`;
//! other types unchanged after trim.

use provider_node_detail::sanitize_provider_node_base_url;

#[test]
fn per_type_suffix_stripping() {
    assert_eq!(
        sanitize_provider_node_base_url("anthropic-compatible".into(), " https://x.test/messages ".into()),
        "https://x.test"
    );
    assert_eq!(
        sanitize_provider_node_base_url("anthropic-compatible".into(), "https://x.test/".into()),
        "https://x.test"
    );
    assert_eq!(
        sanitize_provider_node_base_url("custom-embedding".into(), "https://x.test/embeddings".into()),
        "https://x.test"
    );
    assert_eq!(
        sanitize_provider_node_base_url("other".into(), " https://x.test/messages ".into()),
        "https://x.test/messages"
    );
}
