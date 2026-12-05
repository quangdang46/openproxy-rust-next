//! Qoder regional API constants — the real Rust port of 9router
//! `open-sse/shared/qoder/constants.js` (13 ported exports; all other
//! exports of that JS module are plain constants and stay in JS).
//!
//! Domain types:
//! - [`Region`] (`intl` / `cn`) — [`region_of`] maps a provider id to it
//!   (`"qoder-cn"` → `cn`, everything else → `intl`, JS `===` only).
//! - [`RegionBases`] — the six per-region base URLs. Unknown region keys
//!   fall back to `intl` (`bases[region] || bases[intl]`).
//! - [`Endpoint`] — every URL builder returns this typed enum, with
//!   [`Endpoint::as_str`] for string/wire consumers.
//! - [`Credentials`] + [`inference_base`] — selects `chat`, the `jt-`
//!   alternate, or the CN gateway based on token prefixes.
//! - [`StaticModelConfig`] + [`static_model_config`] — the `smodel`/
//!   `cmodel` fallback blocks; `Value` fields are deliberate: the block is
//!   arbitrary provider JSON by design and consumers extend `key`.
//!
//! Behavioral evidence: `js/9router/open-sse/shared/qoder/constants.js`
//! (lines 22–145 and 203–237) and the crate's `cases.jsonl` (236 recorded
//! cases, replayed by `tests/recorded.rs`).
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates) from the JS
//! semantics port in `src/port.rs`:
//! - **Prototype-chain lookups.** JS `QODER_REGION_BASES[region]` resolves
//!   `Object.prototype` keys (`__proto__`, `constructor`, `toString`, …)
//!   to inherited members (truthy objects/functions), so the `|| intl`
//!   fallback is skipped and the build returns `undefined`-derived values
//!   (`"undefined/api/v1/..."`) or an empty object. The typed API takes a
//!   [`Region`], so those keys cannot be expressed; only `intl`/`cn` and
//!   unknown-keys-fall-back-to-`intl` are representable. The same applies
//!   to `QODER_STATIC_MODEL_CONFIGS[key]` prototype hits.
//! - **`ToPropertyKey` coercions.** JS coerces non-string keys (numbers →
//!   V8 number formatting, arrays → comma-join, objects → `[object
//!   Object]`, `null` → `"null"`) before the lookup; the typed API takes
//!   `&str`/[`StaticModelKey`]/[`Region`] directly. `ToPropertyKey`
//!   remains faithfully implemented in the `napi-compat` scaffold.
//! - **Marker objects.** rust-anything wire markers (`$undefined`, …)
//!   are transport artifacts; the typed API treats them as ordinary JSON
//!   and skips them in recorded replay (9 `$undefined` region cases).
//! - **`undefined` results.** JS returns JS `undefined` for
//!   `openApiBase`/`loginUrl`/`websiteUrl`/`regionBases` on a prototype
//!   hit; the typed API has no such value (`Option::None` if adapted).
//! - **Credential member coercion.** The JS `qoderInferenceBase` reads
//!   `credentials?.apiKey`/`accessToken` with JS truthiness and calls
//!   `.startsWith("jt-")` on a truthy non-string access token (TypeError).
//!   [`Credentials::from_value`] models plain JSON (`str` fields,
//!   falsy/absent → `None`) and rejects a non-string truthy token with the
//!   same V8 error message.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/qoder/constants.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free; the `napi-compat` wire uses
// `unsafe`, so `#![forbid(unsafe_code)]` stays off until it is deleted.

use serde_json::Value;
use std::fmt;

/// The two Qoder regional sites (`constants.js:22-23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Intl,
    Cn,
}

impl Region {
    /// JS string id (`QODER_REGION_INTL` / `QODER_REGION_CN`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Intl => "intl",
            Self::Cn => "cn",
        }
    }

    /// JS `QODER_REGION_BASES[region] || QODER_REGION_BASES[intl]`:
    /// only the exact key `"cn"` selects CN; every other key falls back.
    pub fn from_key(key: &str) -> Self {
        if key == "cn" { Self::Cn } else { Self::Intl }
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `QODER_REGION_BASES[region]` (`constants.js:27-44`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionBases {
    pub chat: &'static str,
    pub chat_alt: &'static str,
    pub open_api: &'static str,
    pub center: &'static str,
    pub login: &'static str,
    pub website: &'static str,
}

pub const INTL_BASES: RegionBases = RegionBases {
    chat: "https://api3.qoder.sh",
    chat_alt: "https://api2.qoder.sh",
    open_api: "https://openapi.qoder.sh",
    center: "https://center.qoder.sh",
    login: "https://qoder.com/device/selectAccounts",
    website: "https://qoder.com",
};

pub const CN_BASES: RegionBases = RegionBases {
    chat: "https://gateway.qoder.com.cn",
    chat_alt: "https://gateway.qoder.com.cn",
    open_api: "https://openapi.qoder.com.cn",
    center: "https://gateway.qoder.com.cn",
    login: "https://qoder.com.cn/device/selectAccounts",
    website: "https://qoder.com.cn",
};

impl Region {
    pub const fn bases(self) -> &'static RegionBases {
        match self {
            Self::Intl => &INTL_BASES,
            Self::Cn => &CN_BASES,
        }
    }
}

impl RegionBases {
    /// JS-shaped `QODER_REGION_BASES[region]` object (key order preserved).
    pub fn to_value(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("chat".into(), Value::from(self.chat));
        m.insert("chatAlt".into(), Value::from(self.chat_alt));
        m.insert("openApi".into(), Value::from(self.open_api));
        m.insert("center".into(), Value::from(self.center));
        m.insert("login".into(), Value::from(self.login));
        m.insert("website".into(), Value::from(self.website));
        Value::Object(m)
    }
}

/// `qoderRegionBases(region)` (`constants.js:48-50`).
pub fn region_bases(region: Region) -> &'static RegionBases {
    region.bases()
}

/// `qoderRegionOf(providerId)` (`constants.js:54-56`): strict equality with
/// `"qoder-cn"`; all other provider ids (including non-strings in JS) → intl.
pub fn region_of(provider_id: &str) -> Region {
    if provider_id == "qoder-cn" {
        Region::Cn
    } else {
        Region::Intl
    }
}

/// Every URL produced by the ported region-aware builders
/// (`constants.js:69-100`). `Endpoint::as_str` is the URL text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    OpenApi,
    DeviceToken,
    UserInfo,
    QuotaUsage,
    RefreshToken,
    Login,
    Website,
    JobTokenExchange,
    ModelList,
}

impl Endpoint {
    /// Build `endpoint` from the region's bases.
    pub fn url(self, region: Region) -> String {
        let b = region.bases();
        match self {
            Self::OpenApi => b.open_api.into(),
            Self::DeviceToken => format!("{}/api/v1/deviceToken/poll", b.open_api),
            Self::UserInfo => format!("{}/api/v1/userinfo", b.open_api),
            Self::QuotaUsage => format!("{}/api/v2/quota/usage", b.open_api),
            Self::RefreshToken => format!("{}/algo/api/v3/user/refresh_token", b.center),
            Self::Login => b.login.into(),
            Self::Website => b.website.into(),
            Self::JobTokenExchange => format!("{}/api/v1/jobToken/exchange", b.open_api),
            Self::ModelList => format!("{}/algo/api/v2/model/list", b.chat),
        }
    }
}

/// Typed names for the convenience builders (`constants.js:69-100`).
pub fn open_api_base(region: Region) -> String {
    Endpoint::OpenApi.url(region)
}

pub fn device_token_url(region: Region) -> String {
    Endpoint::DeviceToken.url(region)
}

pub fn user_info_url(region: Region) -> String {
    Endpoint::UserInfo.url(region)
}

pub fn quota_usage_url(region: Region) -> String {
    Endpoint::QuotaUsage.url(region)
}

pub fn refresh_token_url(region: Region) -> String {
    Endpoint::RefreshToken.url(region)
}

pub fn login_url(region: Region) -> String {
    Endpoint::Login.url(region)
}

pub fn website_url(region: Region) -> String {
    Endpoint::Website.url(region)
}

pub fn job_token_exchange_url(region: Region) -> String {
    Endpoint::JobTokenExchange.url(region)
}

pub fn model_list_url(region: Region) -> String {
    Endpoint::ModelList.url(region)
}

/// Token holder for [`inference_base`] (`constants.js:143-145`). `None`
/// models JS falsy/absent members; a truthy non-string `accessToken` is
/// rejected with the JS `.startsWith` TypeError.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Credentials {
    pub api_key: Option<String>,
    pub access_token: Option<String>,
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

impl Credentials {
    /// Extract `apiKey`/`accessToken` from plain JSON credentials.
    /// `$undefined` (wire marker) is treated as absent.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let obj = match v {
            Value::Object(m) => m,
            _ => return Ok(Self::default()),
        };
        let member = |key: &str| -> Result<Option<String>, String> {
            let raw = match obj.get(key) {
                None | Some(Value::Null) => return Ok(None),
                Some(v) => v,
            };
            if !js_truthy(raw) {
                return Ok(None);
            }
            match raw {
                Value::String(s) => Ok(Some(s.clone())),
                _ if key == "accessToken" => Err(
                    "TypeError: ((intermediate value) || \"\").startsWith is not a function".into(),
                ),
                // A truthy non-string apiKey only reaches `.startsWith`
                // through the accessToken branch after `||`; it can be
                // dropped here, as the JS branch is reached separately.
                _ => Ok(None),
            }
        };
        Ok(Self {
            api_key: member("apiKey")?,
            access_token: member("accessToken")?,
        })
    }
}

/// `qoderInferenceBase(credentials, region)` (`constants.js:143-145`).
/// CN always uses the gateway; intl job tokens (`jt-`) use `chatAlt`,
/// everything else uses `chat`. `None` region means JS `undefined`
/// (defaulted to `intl` in the source).
pub fn inference_base(credentials: &Credentials, region: Option<Region>) -> &'static str {
    if region == Some(Region::Cn) {
        return CN_BASES.chat;
    }
    let raw = credentials
        .api_key
        .as_deref()
        .or(credentials.access_token.as_deref());
    if raw.is_some_and(|s| {
        !s.starts_with("pt-")
            && (s.starts_with("jt-")
                || credentials
                    .access_token
                    .as_deref()
                    .is_some_and(|t| t.starts_with("jt-")))
    }) {
        return INTL_BASES.chat_alt;
    }
    INTL_BASES.chat
}

/// Canonical keys with a static fallback `model_config`
/// (`constants.js:210-227`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticModelKey {
    Sonus,
    Cantus,
}

impl StaticModelKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sonus => "smodel",
            Self::Cantus => "cmodel",
        }
    }

    /// Exact-key lookup — `QODER_STATIC_MODEL_CONFIGS[key]` on a plain
    /// object (prototype keys excluded; see crate docs).
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "smodel" => Some(Self::Sonus),
            "cmodel" => Some(Self::Cantus),
            _ => None,
        }
    }
}

/// Static `model_config` block. Fields mirror the JS object verbatim;
/// arbitrary-JSON fields stay `Value` because the executor consumes the
/// block as JSON. `key` is owned: JS returns a fresh copy with the
/// caller's key applied last (e.g. aliases may overwrite it).
#[derive(Debug, Clone, PartialEq)]
pub struct StaticModelConfig {
    pub model: Value,
    pub format: Value,
    pub source: Value,
    pub url: Value,
    pub key: Value,
    pub display_name: Value,
    pub is_vl: Value,
    pub is_reasoning: Value,
    pub max_input_tokens: Value,
}

impl StaticModelConfig {
    /// JS-shaped object (key order matches the original's insertion order).
    pub fn to_value(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("model".into(), self.model.clone());
        m.insert("format".into(), self.format.clone());
        m.insert("source".into(), self.source.clone());
        m.insert("url".into(), self.url.clone());
        m.insert("key".into(), self.key.clone());
        m.insert("display_name".into(), self.display_name.clone());
        m.insert("is_vl".into(), self.is_vl.clone());
        m.insert("is_reasoning".into(), self.is_reasoning.clone());
        m.insert("max_input_tokens".into(), self.max_input_tokens.clone());
        Value::Object(m)
    }
}

/// `getQoderStaticModelConfig(key)` (`constants.js:235-237`). `None` is JS
/// `null` for unknown keys. The returned block's `key` is the caller's
/// key value, preserving the JS `{...cfg, key}` spread.
pub fn static_model_config(key: &Value) -> Option<StaticModelConfig> {
    let key_text = match key {
        Value::String(s) => s.as_str(),
        _ => return None,
    };
    let display_name = match StaticModelKey::from_key(key_text)? {
        StaticModelKey::Sonus => "Sonus",
        StaticModelKey::Cantus => "Cantus",
    };
    Some(StaticModelConfig {
        model: Value::String(String::new()),
        format: Value::String("openai".into()),
        source: Value::String("system".into()),
        url: Value::String(String::new()),
        key: key.clone(),
        display_name: Value::String(display_name.into()),
        is_vl: Value::Bool(true),
        is_reasoning: Value::Bool(true),
        max_input_tokens: Value::from(180000u64),
    })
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
