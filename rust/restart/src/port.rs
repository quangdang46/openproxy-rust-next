//! Pure helper ported from `src/app/api/version/restart/route.js`
//! (`parsePortFromUrl`, same helper as headroom/start); the POST
//! handler (process IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `parsePortFromUrl(url)` (`route.js:8`).
pub fn parse_port_from_url(url: &str) -> Option<i64> {
    let authority = url.split("://").nth(1).unwrap_or(url);
    let authority = authority.split(['/', '?', '#']).next().unwrap_or(authority);
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let port_str = if let Some(rest) = hostport.strip_prefix('[') {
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
