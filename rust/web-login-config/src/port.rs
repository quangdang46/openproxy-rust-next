//! The Rust port of `open-sse/services/webLoginConfig.js`.
//!
//! `WEB_LOGIN_CONFIGS` entries carry function-valued properties
//! (`validateToken`, `validateCookie`). Functions cannot cross the JSON wire
//! (the recorder's `JSON.stringify` drops them), so the port returns the
//! data fields only — matching what a recording of a cache-hit would
//! capture. Callers that need the validators must stay on the JS side.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

/// `ToString` for the value shapes the recorder can produce. Objects/arrays
/// approximate `Array.prototype.toString` / `Object.prototype.toString`;
/// anything exotic still yields a key that misses the table (→ null), same
/// as the JS lookup for non-matching keys.
fn to_property_key(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => crate::js::string_units(v)
            .map(|u| {
                u.iter()
                    .map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}'))
                    .collect()
            })
            .unwrap_or_else(|| s.clone()),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
                Value::String(_) => to_property_key(item),
                Value::Array(_) => to_property_key(item),
                Value::Object(_) => "[object Object]".to_string(),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn token_source(kind: &str, name: &str, extra: &[(&str, Value)]) -> Value {
    let mut m = Map::new();
    m.insert("type".into(), Value::String(kind.into()));
    m.insert("name".into(), Value::String(name.into()));
    for (k, v) in extra {
        m.insert((*k).into(), v.clone());
    }
    Value::Object(m)
}

fn sources(list: Vec<Value>) -> Value {
    Value::Array(list)
}

fn config(login_url: &str, cookie_domain: &str, token_sources: Value) -> Value {
    let mut m = Map::new();
    m.insert("loginUrl".into(), Value::String(login_url.into()));
    m.insert("cookieDomain".into(), Value::String(cookie_domain.into()));
    m.insert("tokenSources".into(), token_sources);
    Value::Object(m)
}

fn table() -> Vec<(&'static str, Value)> {
    vec![
        (
            "grok-web",
            config(
                "https://grok.com/",
                ".grok.com",
                sources(vec![token_source("cookie", "sso", &[])]),
            ),
        ),
        (
            "chatgpt-web",
            config(
                "https://chatgpt.com/",
                ".chatgpt.com",
                sources(vec![token_source(
                    "cookie",
                    "__Secure-next-auth.session-token",
                    &[],
                )]),
            ),
        ),
        (
            "gemini-web",
            config(
                "https://gemini.google.com/",
                ".google.com",
                sources(vec![
                    token_source("cookie", "__Secure-1PSID", &[]),
                    token_source(
                        "cookie",
                        "__Secure-1PSIDTS",
                        &[("optional", Value::Bool(true))],
                    ),
                ]),
            ),
        ),
        (
            "muse-web",
            config(
                "https://muse.ai/",
                ".muse.ai",
                sources(vec![
                    token_source("cookie", "hatch_sess", &[]),
                    token_source("cookie", "hatch_gw", &[("optional", Value::Bool(true))]),
                    token_source("cookie", "hatch_vml", &[("optional", Value::Bool(true))]),
                    token_source(
                        "cookie",
                        "hatch_native_auth_device",
                        &[("optional", Value::Bool(true))],
                    ),
                ]),
            ),
        ),
        ({
            let mut m = config(
                "https://chat.deepseek.com/sign_in",
                ".deepseek.com",
                sources(vec![token_source("localStorage", "userToken", &[])]),
            );
            if let Value::Object(ref mut o) = m {
                o.insert(
                    "credentialFrom".into(),
                    Value::String("localStorageValue".into()),
                );
            }
            ("deepseek-web", m)
        }),
        (
            "uc-web",
            config(
                "https://uncensored.com/",
                ".uncensored.com",
                sources(vec![
                    token_source("cookie", "__client", &[]),
                    token_source("cookie", "__client_uat", &[]),
                ]),
            ),
        ),
    ]
}

/// Port of `getWebLoginConfig` (`open-sse/services/webLoginConfig.js:80`).
pub fn get_web_login_config(provider_id: serde_json::Value) -> Result<serde_json::Value, String> {
    if is_undef(&provider_id) {
        // `WEB_LOGIN_CONFIGS[undefined]` — key "undefined" misses → null.
        return Ok(Value::Null);
    }
    let key = to_property_key(&provider_id);
    for (id, cfg) in table() {
        if id == key {
            return Ok(cfg);
        }
    }
    Ok(Value::Null)
}

/// Port of `listWebLoginProviders` (`open-sse/services/webLoginConfig.js:84`).
pub fn list_web_login_providers() -> Result<serde_json::Value, String> {
    Ok(Value::Array(
        table()
            .into_iter()
            .map(|(id, _)| Value::String(id.to_string()))
            .collect(),
    ))
}
