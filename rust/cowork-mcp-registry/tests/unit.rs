//! Expectations derived from the JS original
//! (`js/9router/src/app/api/cli-tools/cowork-mcp-registry/route.js:16`):
//! reject non-string/empty, claude-mediated (`mcp.claude.com`),
//! Anthropic-hosted (`api.anthropic.com/mcp`) and template-marked
//! (`<`/`{`) URLs; accept only plain `https://` URLs.

use cowork_mcp_registry::is_direct_connect;
use serde_json::json;

#[test]
fn accepts_plain_https_and_rejects_others() {
    assert!(is_direct_connect(&json!("https://example.com/mcp")));
    assert!(!is_direct_connect(&json!("http://example.com/mcp")));
    assert!(!is_direct_connect(&json!("https://mcp.claude.com/mcp")));
    assert!(!is_direct_connect(&json!("https://api.anthropic.com/mcp/v1")));
    assert!(!is_direct_connect(&json!("https://example.com/{tenant}")));
    assert!(!is_direct_connect(&json!("https://example.com/<id>")));
    assert!(!is_direct_connect(&json!("")));
    assert!(!is_direct_connect(&json!(null)));
    assert!(!is_direct_connect(&json!(42)));
}
