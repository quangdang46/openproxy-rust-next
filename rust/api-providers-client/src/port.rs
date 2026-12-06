//! Pure helpers ported from
//! `src/app/api/providers/client/route.js` (`maskName`, `sanitize`,
//! `parsePositiveInt`, `sortConnections`); the GET handler (DB IO)
//! stays JS. `isUsageEligible` depends on the
//! `USAGE_SUPPORTED_PROVIDERS`/`USAGE_APIKEY_PROVIDERS` tables and
//! `isLeaseConnection` (already ported in minimax-code-lease) — the
//! lease check is inlined here from `minimaxCodeLease.js:54`.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `SAFE_FIELDS` (`route.js:8`).
pub const SAFE_FIELDS: &[&str] = &[
    "id", "provider", "authType", "name", "email", "displayName", "priority", "globalPriority",
    "isActive", "defaultModel", "testStatus", "lastError", "lastErrorAt", "errorCode", "expiresAt",
    "lastUsedAt", "consecutiveUseCount", "createdAt", "updatedAt",
];

/// `SAFE_PSD_FIELDS` (`route.js:15`).
pub const SAFE_PSD_FIELDS: &[&str] = &[
    "baseUrl", "azureEndpoint", "deployment", "apiVersion", "accountId", "region", "projectId",
    "resourceUrl", "proxyPoolId", "connectionProxyEnabled", "connectionProxyUrl", "connectionNoProxy",
    "githubLogin", "githubName", "githubEmail", "githubUserId", "username", "firstName", "lastName",
    "authMethod", "authKind", "profileArn",
];

/// `maskName(name)` (`route.js:27`): long names containing a
/// 32+ char `[A-Za-z0-9_-]` run are masked to `first8***`.
pub fn mask_name(name: &Value) -> Value {
    let Some(s) = name.as_str() else {
        return name.clone();
    };
    if s.chars().count() <= 16 {
        return name.clone();
    }
    // Run detection over bytes (the class is ASCII-only).
    let bytes = s.as_bytes();
    let mut run = 0usize;
    let mut found = false;
    for &b in bytes {
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
            run += 1;
            if run >= 32 {
                found = true;
                break;
            }
        } else {
            run = 0;
        }
    }
    if found {
        json!(format!("{}***", s.chars().take(8).collect::<String>()))
    } else {
        name.clone()
    }
}

/// `sanitize(c)` (`route.js:33`): whitelisted fields only, name
/// masked, `providerSpecificData` whitelisted when present.
pub fn sanitize(c: &Value) -> Value {
    let mut safe = Map::new();
    if let Some(obj) = c.as_object() {
        for f in SAFE_FIELDS {
            if let Some(v) = obj.get(*f) {
                safe.insert((*f).to_string(), v.clone());
            }
        }
        if let Some(name) = safe.get("name").cloned() {
            let masked = mask_name(&name);
            safe.insert("name".to_string(), masked);
        }
        if let Some(psd) = obj.get("providerSpecificData") {
            let mut clean = Map::new();
            if let Some(psd_obj) = psd.as_object() {
                for f in SAFE_PSD_FIELDS {
                    if let Some(v) = psd_obj.get(*f) {
                        clean.insert((*f).to_string(), v.clone());
                    }
                }
            }
            safe.insert("providerSpecificData".to_string(), Value::Object(clean));
        }
    }
    Value::Object(safe)
}

/// `isLeaseConnection(credentials)` inlined
/// (`minimaxCodeLease.js:54`): `authType === "mcode-lease"`.
fn is_lease_connection(c: &Value) -> bool {
    c.get("authType") == Some(&Value::String("mcode-lease".into()))
}

/// `isUsageEligible(connection)` (`route.js:47`) over explicit
/// provider tables (the JS reads `USAGE_SUPPORTED_PROVIDERS` /
/// `USAGE_APIKEY_PROVIDERS`).
pub fn is_usage_eligible(connection: &Value, supported: &[&str], apikey_providers: &[&str]) -> bool {
    let Some(provider) = connection.get("provider").and_then(Value::as_str) else {
        return false;
    };
    supported.contains(&provider)
        && (connection.get("authType") == Some(&Value::String("oauth".into()))
            || is_lease_connection(connection)
            || apikey_providers.contains(&provider))
}

/// `parsePositiveInt(value, fallback)` (`route.js:53`):
/// `parseInt(value, 10)`, finite and > 0, else `fallback`.
pub fn parse_positive_int(value: Option<&Value>, fallback: i64) -> i64 {
    let raw = match value {
        None | Some(Value::Null) => return fallback,
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => return fallback,
    };
    parse_int10(&raw).filter(|p| *p > 0).unwrap_or(fallback)
}

/// JS `parseInt(s, 10)`: leading whitespace/sign, digits until the
/// first non-digit; `NaN` when no digits.
pub fn parse_int10(s: &str) -> Option<i64> {
    let t = s.trim_start();
    let (sign, digits) = match t.strip_prefix('-') {
        Some(r) => (-1i64, r),
        None => (1i64, t.strip_prefix('+').unwrap_or(t)),
    };
    let taken: String = digits.chars().take_while(|c| c.is_ascii_digit()).collect();
    if taken.is_empty() {
        return None;
    }
    taken.parse::<i64>().ok().map(|n| sign * n)
}

/// `sortConnections(connections, sort)` (`route.js:58`): provider
/// order by supported-list index then localeCompare, or priority
/// (`?? MAX_SAFE_INTEGER`) then provider localeCompare. JS sort is
/// stable; `localeCompare` is approximated by code-unit order.
pub fn sort_connections(connections: &[Value], sort: &str, supported: &[&str]) -> Vec<Value> {
    let mut list: Vec<Value> = connections.to_vec();
    if sort == "provider" {
        list.sort_by(|a, b| {
            let pa = a.get("provider").and_then(Value::as_str).unwrap_or_default();
            let pb = b.get("provider").and_then(Value::as_str).unwrap_or_default();
            let ia = supported.iter().position(|p| *p == pa).map(|i| i as i64).unwrap_or(-1);
            let ib = supported.iter().position(|p| *p == pb).map(|i| i as i64).unwrap_or(-1);
            ia.cmp(&ib).then_with(|| pa.cmp(pb))
        });
    } else {
        list.sort_by(|a, b| {
            let pra = a.get("priority").and_then(Value::as_f64).unwrap_or(9_007_199_254_740_992.0);
            let prb = b.get("priority").and_then(Value::as_f64).unwrap_or(9_007_199_254_740_992.0);
            pra.partial_cmp(&prb)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let pa = a.get("provider").and_then(Value::as_str).unwrap_or_default();
                    let pb = b.get("provider").and_then(Value::as_str).unwrap_or_default();
                    pa.cmp(pb)
                })
        });
    }
    list
}
