//! Pure helper ported from `src/app/api/headroom/start/route.js`
//! (`parsePortFromUrl`); the POST handler (process IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `parsePortFromUrl(url)` (`route.js:8`): `new URL(url).port`
/// parsed as int, valid iff `0 < p < 65536`, else `null`.
pub fn parse_port_from_url(url: &str) -> Option<i64> {
    // JS URL port: after the first ':' of the authority, digits
    // only, and the URL parser rejects ports > 65535. A missing
    // port yields "" whose parseInt is NaN -> null.
    let authority = url.split("://").nth(1).unwrap_or(url);
    let authority = authority.split(['/', '?', '#']).next().unwrap_or(authority);
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let port_str = if let Some(rest) = hostport.strip_prefix('[') {
        // IPv6 literal: port follows ']'.
        rest.split(']').nth(1)?.strip_prefix(':')?
    } else {
        hostport.rsplit_once(':').map(|(_, p)| p)?
    };
    let port: i64 = port_str.parse().ok()?;
    if port > 0 && port < 65536 {
        Some(port)
    } else {
        None
    }
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (process IO) stays JS".to_string())
}
