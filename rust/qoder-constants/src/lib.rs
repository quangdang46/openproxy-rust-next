//! Qoder regional API constants — `open-sse/shared/qoder/constants.js`.
//!
//! Real-Rust port of the 13 function exports, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! wrapper at `js/9router/open-sse/shared/qoder/constants.js` (the pure
//! `QODER_*` constants stay in JS; only the functions crossed the wire).
//!
//! Semantics, mirroring the recorded JS original:
//! - `qoderRegionBases(region)` looks the region key up in a two-entry
//!   table (`intl`/`cn`) after JS `ToPropertyKey` coercion of the
//!   argument — `"cn"` → CN, `"intl"` → INTL, anything else → INTL.
//!   Two JS-only corners cannot be represented in the typed API and
//!   are documented divergences (see below): `Object.prototype` member
//!   keys (`"__proto__"`, `"constructor"`, …) resolve to inherited
//!   members in JS, and the returned object is a fresh copy each call.
//! - All `qoder*Url`/`qoder*Base` functions derive from the region
//!   bases; a prototype-member region key makes the member reads yield
//!   JS `undefined`, which string-interpolates as the literal
//!   `"undefined"` in the `*Url` functions while `qoderOpenApiBase`/
//!   `qoderLoginUrl`/`qoderWebsiteUrl` return `undefined` itself
//!   (`None` in the typed API).
//! - `qoderRegionOf(providerId)` is a strict `=== "qoder-cn"` check —
//!   only the exact string maps to CN.
//! - `qoderInferenceBase(credentials, region)` returns the CN gateway
//!   for `region === "cn"`; otherwise picks `api2` (chatAlt) when the
//!   effective token (`apiKey || accessToken`) or `accessToken` alone
//!   is a non-`pt-` string starting `jt-`, reproducing the JS
//!   `(credentials?.accessToken || "").startsWith("jt-")` TypeError
//!   when `accessToken` is truthy but not a string.
//! - `getQoderStaticModelConfig(key)` returns a fresh `model_config`
//!   object for `smodel`/`cmodel` (the caller's `key` value echoed
//!   verbatim), `{key}` alone for prototype-member keys, and `None`
//!   (JS `null`) otherwise.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (248 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, …) are
//!   a rust-anything wire-encoding artifact; the typed API treats them
//!   as ordinary objects. Cases containing them are skipped and
//!   counted.
//! - **`Object.prototype` member hits.** JS returns the inherited
//!   member itself (object/function); `qoder_region_bases` returns
//!   `None` and the URL functions reproduce the observable
//!   `"undefined"`/`undefined` outcomes.
//! - **`undefined` own-properties** cannot appear in plain JSON;
//!   absent members model JS `undefined` throughout.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/qoder/constants.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module retains the scaffold's `unsafe`
// buffer access, so the crate cannot carry `#![forbid(unsafe_code)]`
// until that feature is deleted.

use serde_json::{Map, Value};

/// `QODER_REGION_INTL`.
pub const QODER_REGION_INTL: &str = "intl";
/// `QODER_REGION_CN`.
pub const QODER_REGION_CN: &str = "cn";

/// Region selected by `qoderRegionOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QoderRegion {
    Intl,
    Cn,
}

impl QoderRegion {
    /// The JS string the original returns (`"intl"` / `"cn"`).
    pub fn as_str(self) -> &'static str {
        match self {
            QoderRegion::Intl => QODER_REGION_INTL,
            QoderRegion::Cn => QODER_REGION_CN,
        }
    }
}

/// The six base URLs of a Qoder region (`QODER_REGION_BASES[region]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionBases {
    pub chat: &'static str,
    pub chat_alt: &'static str,
    pub open_api: &'static str,
    pub center: &'static str,
    pub login: &'static str,
    pub website: &'static str,
}

impl RegionBases {
    /// `QODER_REGION_BASES.intl`.
    pub const INTL: RegionBases = RegionBases {
        chat: "https://api3.qoder.sh",
        chat_alt: "https://api2.qoder.sh",
        open_api: "https://openapi.qoder.sh",
        center: "https://center.qoder.sh",
        login: "https://qoder.com/device/selectAccounts",
        website: "https://qoder.com",
    };
    /// `QODER_REGION_BASES.cn`.
    pub const CN: RegionBases = RegionBases {
        chat: "https://gateway.qoder.com.cn",
        chat_alt: "https://gateway.qoder.com.cn",
        open_api: "https://openapi.qoder.com.cn",
        center: "https://gateway.qoder.com.cn",
        login: "https://qoder.com.cn/device/selectAccounts",
        website: "https://qoder.com.cn",
    };

    /// The JS-shaped bases object (key order matches the original's
    /// insertion order).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("chat".into(), Value::String(self.chat.into()));
        m.insert("chatAlt".into(), Value::String(self.chat_alt.into()));
        m.insert("openApi".into(), Value::String(self.open_api.into()));
        m.insert("center".into(), Value::String(self.center.into()));
        m.insert("login".into(), Value::String(self.login.into()));
        m.insert("website".into(), Value::String(self.website.into()));
        Value::Object(m)
    }
}

// ---- JS coercion helpers -------------------------------------------------

/// JS truthiness on plain JSON.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj.key` / `obj?.key` — objects only; primitives yield `undefined`.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// JS `ToString(number)` — V8-exact formatting via `js-bridge`.
fn num_to_string(v: &Value) -> String {
    v.as_f64()
        .map(js_bridge::js::number_to_string)
        .unwrap_or_default()
}

/// JS `ToPropertyKey` for the values plain JSON can carry: objects and
/// arrays coerce through `ToString` (`["cn"]` → `"cn"`, `{}` →
/// `"[object Object]"`).
fn to_property_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(_) => num_to_string(v),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Bool(b) => b.to_string(),
                Value::Number(_) => num_to_string(x),
                Value::Array(_) | Value::Object(_) => "[object Object]".into(),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// Property names that resolve through `Object.prototype` on a plain
/// object literal — `QODER_REGION_BASES["__proto__"]` etc. return the
/// inherited member (object or function), which is truthy and skips
/// the `|| intl` fallback.
fn is_proto_member(key: &str) -> bool {
    matches!(
        key,
        "__proto__"
            | "constructor"
            | "hasOwnProperty"
            | "isPrototypeOf"
            | "propertyIsEnumerable"
            | "toLocaleString"
            | "toString"
            | "valueOf"
            | "__defineGetter__"
            | "__defineSetter__"
            | "__lookupGetter__"
            | "__lookupSetter__"
    )
}

/// Which region-table entry a coerced key hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RegionKind {
    Intl,
    Cn,
    /// The lookup hit an `Object.prototype` member — property reads on
    /// it yield `undefined`.
    Proto,
}

/// `QODER_REGION_BASES[region] || QODER_REGION_BASES[intl]` membership.
fn region_kind(region: &Value) -> RegionKind {
    let key = to_property_key(region);
    if key == QODER_REGION_CN {
        RegionKind::Cn
    } else if key == QODER_REGION_INTL {
        RegionKind::Intl
    } else if is_proto_member(&key) {
        RegionKind::Proto
    } else {
        RegionKind::Intl
    }
}

fn bases_for(kind: RegionKind) -> Option<&'static RegionBases> {
    match kind {
        RegionKind::Cn => Some(&RegionBases::CN),
        RegionKind::Intl => Some(&RegionBases::INTL),
        RegionKind::Proto => None,
    }
}

/// `qoderRegionBases(region)` — the region's base-URL set.
///
/// `None` models the JS `Object.prototype`-member hit (inherited
/// member, not a bases object); every other key yields `Some`.
pub fn qoder_region_bases(region: &Value) -> Option<RegionBases> {
    bases_for(region_kind(region)).copied()
}

/// `qoderRegionOf(providerId)` — `"cn"` only for the exact string
/// `"qoder-cn"`, `"intl"` otherwise.
pub fn qoder_region_of(provider_id: &Value) -> QoderRegion {
    if provider_id == &Value::String("qoder-cn".into()) {
        QoderRegion::Cn
    } else {
        QoderRegion::Intl
    }
}

/// `qoderRegionBases(region).<member>` — `None` on a prototype hit
/// (JS `undefined`).
fn member<'a>(
    kind: RegionKind,
    f: impl FnOnce(&'static RegionBases) -> &'a str,
) -> Option<&'a str> {
    bases_for(kind).map(f)
}

/// `qoderOpenApiBase(region)` — `None` = JS `undefined`.
pub fn qoder_open_api_base(region: &Value) -> Option<&'static str> {
    member(region_kind(region), |b| b.open_api)
}

/// `qoderDeviceTokenUrl(region)` — `${openApiBase}/api/v1/deviceToken/poll`;
/// a prototype hit interpolates JS `undefined` as `"undefined"`.
pub fn qoder_device_token_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.open_api).unwrap_or("undefined");
    format!("{base}/api/v1/deviceToken/poll")
}

/// `qoderUserInfoUrl(region)`.
pub fn qoder_user_info_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.open_api).unwrap_or("undefined");
    format!("{base}/api/v1/userinfo")
}

/// `qoderQuotaUsageUrl(region)`.
pub fn qoder_quota_usage_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.open_api).unwrap_or("undefined");
    format!("{base}/api/v2/quota/usage")
}

/// `qoderRefreshTokenUrl(region)` — built on `.center`.
pub fn qoder_refresh_token_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.center).unwrap_or("undefined");
    format!("{base}/algo/api/v3/user/refresh_token")
}

/// `qoderLoginUrl(region)` — `None` = JS `undefined`.
pub fn qoder_login_url(region: &Value) -> Option<&'static str> {
    member(region_kind(region), |b| b.login)
}

/// `qoderWebsiteUrl(region)` — `None` = JS `undefined`.
pub fn qoder_website_url(region: &Value) -> Option<&'static str> {
    member(region_kind(region), |b| b.website)
}

/// `qoderJobTokenExchangeUrl(region)`.
pub fn qoder_job_token_exchange_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.open_api).unwrap_or("undefined");
    format!("{base}/api/v1/jobToken/exchange")
}

/// `qoderModelListUrl(region)` — built on `.chat`.
pub fn qoder_model_list_url(region: &Value) -> String {
    let base = member(region_kind(region), |b| b.chat).unwrap_or("undefined");
    format!("{base}/algo/api/v2/model/list")
}

/// `qoderInferenceBase(credentials, region)`.
///
/// `region` is `None` for the JS default (`QODER_REGION_INTL`); only
/// the exact string `"cn"` selects the CN gateway — every other value
/// (including `null`) takes the intl path, matching `===`.
///
/// Returns `Err` with the V8 `TypeError` message when `accessToken` is
/// truthy but not a string and the `(accessToken || "").startsWith`
/// call would throw.
pub fn qoder_inference_base(
    credentials: &Value,
    region: Option<&Value>,
) -> Result<&'static str, String> {
    if matches!(region, Some(Value::String(s)) if s == QODER_REGION_CN) {
        return Ok(RegionBases::CN.chat);
    }
    // `credentials?.apiKey || credentials?.accessToken` — first truthy.
    let api_key = prop(credentials, "apiKey").filter(|v| js_truthy(v));
    let access_token = prop(credentials, "accessToken").filter(|v| js_truthy(v));
    let raw = api_key.or(access_token);
    if let Some(Value::String(raw_s)) = raw
        && !raw_s.starts_with("pt-")
    {
        if raw_s.starts_with("jt-") {
            return Ok(RegionBases::INTL.chat_alt);
        }
        // `(credentials?.accessToken || "").startsWith("jt-")` — a
        // truthy non-string accessToken has no `.startsWith` → TypeError.
        match access_token {
            Some(Value::String(s)) if s.starts_with("jt-") => {
                return Ok(RegionBases::INTL.chat_alt);
            }
            Some(v) if !matches!(v, Value::String(_)) => {
                return Err(
                    "TypeError: ((intermediate value) || \"\").startsWith is not a function"
                        .to_string(),
                );
            }
            _ => {}
        }
    }
    Ok(RegionBases::INTL.chat)
}

fn static_model_config(key: &str, display_name: &str) -> Value {
    let mut m = Map::new();
    m.insert("model".into(), Value::String(String::new()));
    m.insert("format".into(), Value::String("openai".into()));
    m.insert("source".into(), Value::String("system".into()));
    m.insert("url".into(), Value::String(String::new()));
    m.insert("key".into(), Value::String(key.into()));
    m.insert("display_name".into(), Value::String(display_name.into()));
    m.insert("is_vl".into(), Value::Bool(true));
    m.insert("is_reasoning".into(), Value::Bool(true));
    m.insert("max_input_tokens".into(), Value::from(180000));
    Value::Object(m)
}

/// `getQoderStaticModelConfig(key)` — the static `model_config` for a
/// canonical Qoder key.
///
/// `Some` carries the fresh config object (`{...cfg, key}` — the
/// caller's `key` value echoed verbatim, including non-string keys);
/// prototype-member keys yield `{key}` alone, matching the JS spread
/// of `Object.prototype`. `None` is JS `null` for unknown keys.
pub fn get_qoder_static_model_config(key: &Value) -> Option<Value> {
    let prop_key = to_property_key(key);
    if is_proto_member(&prop_key) {
        let mut m = Map::new();
        m.insert("key".into(), key.clone());
        return Some(Value::Object(m));
    }
    let mut cfg = match prop_key.as_str() {
        "smodel" => static_model_config("smodel", "Sonus"),
        "cmodel" => static_model_config("cmodel", "Cantus"),
        _ => return None,
    };
    // `{ ...cfg, key }` — the caller's key overwrites `key`.
    if let Value::Object(m) = &mut cfg {
        m.insert("key".into(), key.clone());
    }
    Some(cfg)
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
