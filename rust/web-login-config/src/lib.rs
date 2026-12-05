//! Web-login provider catalog — real Rust port of 9router
//! `open-sse/services/webLoginConfig.js` (source lines 10-86).
//!
//! API:
//! - [`WebLoginConfig`] / [`TokenSource`] / [`TokenSourceKind`] — the typed
//!   catalog entries. `loginUrl`, `cookieDomain`, source names and the
//!   deepseek `credentialFrom` value are verbatim from the JS table.
//! - [`get_web_login_config`] — `WEB_LOGIN_CONFIGS[id] || null` for the six
//!   own keys (plus the JS `Object.prototype` member reads the recorded
//!   oracle exposes).
//! - [`list_web_login_providers`] — `Object.keys(WEB_LOGIN_CONFIGS)`.
//!
//! ## Evidence and semantics
//!
//! Source: `js/9router/open-sse/services/webLoginConfig.js:10-78` (table),
//! `:80` (`getWebLoginConfig`), `:84` (`listWebLoginProviders`); the JS
//! module already delegates to this crate's N-API bridge. Behavioral notes:
//! `docs/migration/incoming/web-login-config.md` and
//! `docs/design/web-login-service.md:54` (provider matrix).
//! The recorded oracle is `cases.jsonl` (57 cases, fingerprint in
//! `recorded-from.json`): all six provider lookups, every reachable
//! `Object.prototype` member, array-key coercion, and non-matching scalars.
//!
//! JS prototype-member reads are modeled explicitly: `"constructor"` returns
//! a function marker named `Object`, other member names return markers named
//! after the member, and `"__proto__"` returns `{}` (`Object.prototype` has
//! no enumerable own keys). Function-valued config properties
//! (`deepseek-web.validateToken`, `uc-web` tokenSource `validateCookie`) are
//! surfaced as `{"$function": name}` markers, mirroring the recorded wire
//! format — the live validators remain JS-side; see the documented caveat
//! in `docs/migration/incoming/web-login-config.md`.
//!
//! ## Documented divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - The real API takes `Option<&str>` for the provider id rather than an
//!   arbitrary JS value: `None` models JS `undefined`, `Some("")` the empty
//!   key. JS `ToString` coercions of numbers/booleans/objects/arrays are
//!   deliberately not reproduced — none of them can hit a catalog key except
//!   `["grok-web"]`, which the `tests/recorded.rs` harness decodes to its
//!   single string element. Non-string coercions are counted as skipped.
//! - The catalog does not expose the JS validator *functions*; it exposes
//!   their `$function` markers exactly as the oracle records them. Consumers
//!   needing executable validators must call the JS implementations.
//! - `prototype_member` is limited to members present in the recorded corpus
//!   (the standard `Object.prototype` set). Unknown keys return `null`, as
//!   the JS lookup does.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` keeps working during the JS→Rust transition.
//! The real API is `unsafe`-free; the compat wire retains `unsafe` buffer
//! access, so the crate cannot carry `#![forbid(unsafe_code)]` until the
//! feature is deleted.

use serde_json::{Map, Value, json};

/// The `type` of a token source in a web-login config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenSourceKind {
    /// A browser cookie matching `cookieDomain`.
    Cookie,
    /// A `localStorage` entry.
    LocalStorage,
}

impl TokenSourceKind {
    /// The JS string ID used in `tokenSources[]`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cookie => "cookie",
            Self::LocalStorage => "localStorage",
        }
    }
}

/// One `tokenSources[]` entry of a config (`webLoginConfig.js:11-14` typedef).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenSource {
    pub kind: TokenSourceKind,
    pub name: &'static str,
    /// JS `optional?: true` — non-optional sources are required for `ready`.
    pub optional: bool,
    /// JS `validateCookie` arrow function, as the recorder's `$function` marker.
    pub validate_cookie: Option<&'static str>,
}

impl TokenSource {
    const fn cookie(name: &'static str) -> Self {
        Self {
            kind: TokenSourceKind::Cookie,
            name,
            optional: false,
            validate_cookie: None,
        }
    }

    const fn optional_cookie(name: &'static str) -> Self {
        Self {
            kind: TokenSourceKind::Cookie,
            name,
            optional: true,
            validate_cookie: None,
        }
    }

    const fn local_storage(name: &'static str) -> Self {
        Self {
            kind: TokenSourceKind::LocalStorage,
            name,
            optional: false,
            validate_cookie: None,
        }
    }

    /// Serialize in the JS object's key order: `type`, `name`, then extras.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("type".into(), Value::String(self.kind.as_str().into()));
        m.insert("name".into(), Value::String(self.name.into()));
        if self.optional {
            m.insert("optional".into(), Value::Bool(true));
        }
        if let Some(name) = self.validate_cookie {
            m.insert("validateCookie".into(), json!({ "$function": name }));
        }
        Value::Object(m)
    }
}

/// One `WEB_LOGIN_CONFIGS` entry (`webLoginConfig.js:10-78`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebLoginConfig {
    pub login_url: &'static str,
    pub cookie_domain: &'static str,
    pub token_sources: Vec<TokenSource>,
    /// `credentialFrom` on deepseek-web only (`:50`).
    pub credential_from: Option<&'static str>,
    /// `validateToken` on deepseek-web only (`:52-61`), as a `$function` marker.
    pub validate_token: Option<&'static str>,
}

impl WebLoginConfig {
    /// Serialize in the JS object's key order: the three common fields,
    /// then `credentialFrom` and `validateToken` where present.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("loginUrl".into(), Value::String(self.login_url.into()));
        m.insert(
            "cookieDomain".into(),
            Value::String(self.cookie_domain.into()),
        );
        m.insert(
            "tokenSources".into(),
            Value::Array(
                self.token_sources
                    .iter()
                    .map(TokenSource::to_value)
                    .collect(),
            ),
        );
        if let Some(v) = self.credential_from {
            m.insert("credentialFrom".into(), Value::String(v.into()));
        }
        if let Some(name) = self.validate_token {
            m.insert("validateToken".into(), json!({ "$function": name }));
        }
        Value::Object(m)
    }
}

/// The ordered catalog: `Object.keys(WEB_LOGIN_CONFIGS)` order is the table
/// order (`webLoginConfig.js:10-78`).
/// `std::sync::LazyLock` keeps the `Vec` builders runtime-safe while the
/// catalog stays an immutable shared slice.
pub static WEB_LOGIN_CONFIGS: std::sync::LazyLock<Vec<(&'static str, WebLoginConfig)>> =
    std::sync::LazyLock::new(|| {
        vec![
            (
                "grok-web",
                WebLoginConfig {
                    login_url: "https://grok.com/",
                    cookie_domain: ".grok.com",
                    token_sources: vec![TokenSource::cookie("sso")],
                    credential_from: None,
                    validate_token: None,
                },
            ),
            (
                "chatgpt-web",
                WebLoginConfig {
                    login_url: "https://chatgpt.com/",
                    cookie_domain: ".chatgpt.com",
                    token_sources: vec![TokenSource::cookie("__Secure-next-auth.session-token")],
                    credential_from: None,
                    validate_token: None,
                },
            ),
            (
                "gemini-web",
                WebLoginConfig {
                    login_url: "https://gemini.google.com/",
                    cookie_domain: ".google.com",
                    token_sources: vec![
                        TokenSource::cookie("__Secure-1PSID"),
                        TokenSource::optional_cookie("__Secure-1PSIDTS"),
                    ],
                    credential_from: None,
                    validate_token: None,
                },
            ),
            (
                "muse-web",
                WebLoginConfig {
                    login_url: "https://muse.ai/",
                    cookie_domain: ".muse.ai",
                    token_sources: vec![
                        TokenSource::cookie("hatch_sess"),
                        TokenSource::optional_cookie("hatch_gw"),
                        TokenSource::optional_cookie("hatch_vml"),
                        TokenSource::optional_cookie("hatch_native_auth_device"),
                    ],
                    credential_from: None,
                    validate_token: None,
                },
            ),
            (
                "deepseek-web",
                WebLoginConfig {
                    login_url: "https://chat.deepseek.com/sign_in",
                    cookie_domain: ".deepseek.com",
                    token_sources: vec![TokenSource::local_storage("userToken")],
                    credential_from: Some("localStorageValue"),
                    validate_token: Some("validateToken"),
                },
            ),
            (
                "uc-web",
                WebLoginConfig {
                    login_url: "https://uncensored.com/",
                    cookie_domain: ".uncensored.com",
                    token_sources: vec![
                        TokenSource::cookie("__client"),
                        TokenSource {
                            kind: TokenSourceKind::Cookie,
                            name: "__client_uat",
                            optional: false,
                            validate_cookie: Some("validateCookie"),
                        },
                    ],
                    credential_from: None,
                    validate_token: None,
                },
            ),
        ]
    });

/// `Object.prototype` members reachable through `WEB_LOGIN_CONFIGS[key]`,
/// serialized as the recorder's `enc` emits them (functions → `{"$function":
/// name}`, `__proto__` → `Object.prototype` → `{}`). Every member is truthy,
/// so `|| null` keeps it.
fn prototype_member(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => json!({ "$function": "Object" }),
        "__proto__" => json!({}),
        "toString"
        | "toLocaleString"
        | "valueOf"
        | "hasOwnProperty"
        | "isPrototypeOf"
        | "propertyIsEnumerable"
        | "__defineGetter__"
        | "__defineSetter__"
        | "__lookupGetter__"
        | "__lookupSetter__" => json!({ "$function": key }),
        _ => return None,
    })
}

/// Port of `getWebLoginConfig` (`webLoginConfig.js:80`):
/// `WEB_LOGIN_CONFIGS[providerId] || null`.
///
/// `None` models JS `undefined` (the `"undefined"` key misses). Own keys hit
/// the typed catalog; other keys fall through to the `Object.prototype`
/// member table; everything else is `None` (JS `null`).
pub fn get_web_login_config(provider_id: Option<&str>) -> Option<WebLoginConfig> {
    let key = provider_id?;
    if let Some((_, cfg)) = WEB_LOGIN_CONFIGS.iter().find(|(id, _)| *id == key) {
        return Some(cfg.clone());
    }
    None
}

/// The `Value` form of a lookup, including inherited `Object.prototype`
/// members the recorder serializes as `$function`/`{}` markers.
///
/// Use this when replaying the recorded JS oracle; typed consumers should
/// use [`get_web_login_config`].
pub fn get_web_login_config_value(provider_id: Option<&Value>) -> Value {
    let Some(id) = provider_id else {
        return Value::Null;
    };
    let key = match id {
        Value::String(s) => s.as_str(),
        _ => return Value::Null,
    };
    if let Some(cfg) = get_web_login_config(Some(key)) {
        return cfg.to_value();
    }
    prototype_member(key).unwrap_or(Value::Null)
}

/// Port of `listWebLoginProviders` (`webLoginConfig.js:84`): `Object.keys`.
pub fn list_web_login_providers() -> Vec<&'static str> {
    WEB_LOGIN_CONFIGS.iter().map(|(id, _)| *id).collect()
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
