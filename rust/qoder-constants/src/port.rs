//! The Rust port of `open-sse/shared/qoder/constants.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// `a?.b` / member access: primitives yield undefined.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => !is_undef(v),
    }
}

const INTL: &str = "intl";
const CN: &str = "cn";

struct RegionBases {
    chat: &'static str,
    chat_alt: &'static str,
    open_api: &'static str,
    center: &'static str,
    login: &'static str,
    website: &'static str,
}

const INTL_BASES: RegionBases = RegionBases {
    chat: "https://api3.qoder.sh",
    chat_alt: "https://api2.qoder.sh",
    open_api: "https://openapi.qoder.sh",
    center: "https://center.qoder.sh",
    login: "https://qoder.com/device/selectAccounts",
    website: "https://qoder.com",
};

const CN_BASES: RegionBases = RegionBases {
    chat: "https://gateway.qoder.com.cn",
    chat_alt: "https://gateway.qoder.com.cn",
    open_api: "https://openapi.qoder.com.cn",
    center: "https://gateway.qoder.com.cn",
    login: "https://qoder.com.cn/device/selectAccounts",
    website: "https://qoder.com.cn",
};

/// JS `ToPropertyKey` for the values the wire can carry: objects/arrays
/// coerce through `ToString` (`["cn"]` → `"cn"`, `{}` → `"[object Object]"`).
fn to_property_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(_) => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other if is_undef(other) => String::new(),
                Value::String(s) => s.clone(),
                Value::Bool(b) => b.to_string(),
                Value::Number(_) => js_bridge::js::as_number(x)
                    .map(js_bridge::js::number_to_string)
                    .unwrap_or_default(),
                Value::Array(_) | Value::Object(_) => "[object Object]".into(),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) if o.len() == 1 && o.contains_key("$undefined") => "undefined".into(),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// Property names that resolve through `Object.prototype` on a plain object
/// literal — `QODER_REGION_BASES["__proto__"]` etc. return the inherited
/// member (object or function), which is truthy and skips the `|| intl`.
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

enum RegionKind {
    Intl,
    Cn,
    /// The lookup hit an `Object.prototype` member — property reads on it
    /// yield `undefined`.
    Proto,
}

/// `QODER_REGION_BASES[region] || QODER_REGION_BASES[intl]`.
fn region_kind(region: &Value) -> RegionKind {
    let key = to_property_key(region);
    if key == CN {
        RegionKind::Cn
    } else if key == INTL {
        RegionKind::Intl
    } else if is_proto_member(&key) {
        RegionKind::Proto
    } else {
        RegionKind::Intl
    }
}

fn bases_for(kind: &RegionKind) -> Option<&'static RegionBases> {
    match kind {
        RegionKind::Cn => Some(&CN_BASES),
        RegionKind::Intl => Some(&INTL_BASES),
        RegionKind::Proto => None,
    }
}

fn bases_obj(b: &RegionBases) -> Value {
    let mut m = Map::new();
    m.insert("chat".into(), Value::String(b.chat.into()));
    m.insert("chatAlt".into(), Value::String(b.chat_alt.into()));
    m.insert("openApi".into(), Value::String(b.open_api.into()));
    m.insert("center".into(), Value::String(b.center.into()));
    m.insert("login".into(), Value::String(b.login.into()));
    m.insert("website".into(), Value::String(b.website.into()));
    Value::Object(m)
}

/// Port of `qoderRegionBases` (`open-sse/shared/qoder/constants.js:42`).
pub fn qoder_region_bases(region: Value) -> Result<Value, String> {
    match region_kind(&region) {
        RegionKind::Proto => {
            // JS returns the inherited Object.prototype member (object or
            // function). Functions cannot cross the wire; an empty object
            // is the closest JSON approximation.
            Ok(Value::Object(Map::new()))
        }
        kind => Ok(bases_obj(bases_for(&kind).unwrap())),
    }
}

/// Port of `qoderRegionOf` (`open-sse/shared/qoder/constants.js:47`).
pub fn qoder_region_of(provider_id: Value) -> Result<Value, String> {
    let out = if provider_id == Value::String("qoder-cn".into()) {
        CN
    } else {
        INTL
    };
    Ok(Value::String(out.into()))
}

/// `qoderRegionBases(region).<member>` — `undefined` on a prototype hit.
fn member<'a>(
    kind: &RegionKind,
    f: impl FnOnce(&'static RegionBases) -> &'a str,
) -> Option<&'a str> {
    bases_for(kind).map(f)
}

/// Port of `qoderOpenApiBase` (`open-sse/shared/qoder/constants.js:61`).
pub fn qoder_open_api_base(region: Value) -> Result<Value, String> {
    match member(&region_kind(&region), |b| b.open_api) {
        Some(s) => Ok(Value::String(s.into())),
        None => Ok(js_bridge::js::undefined()),
    }
}

/// Port of `qoderDeviceTokenUrl` (`open-sse/shared/qoder/constants.js:64`).
pub fn qoder_device_token_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.open_api).unwrap_or("undefined");
    Ok(Value::String(format!("{base}/api/v1/deviceToken/poll")))
}

/// Port of `qoderUserInfoUrl` (`open-sse/shared/qoder/constants.js:67`).
pub fn qoder_user_info_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.open_api).unwrap_or("undefined");
    Ok(Value::String(format!("{base}/api/v1/userinfo")))
}

/// Port of `qoderQuotaUsageUrl` (`open-sse/shared/qoder/constants.js:70`).
pub fn qoder_quota_usage_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.open_api).unwrap_or("undefined");
    Ok(Value::String(format!("{base}/api/v2/quota/usage")))
}

/// Port of `qoderRefreshTokenUrl` (`open-sse/shared/qoder/constants.js:73`).
pub fn qoder_refresh_token_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.center).unwrap_or("undefined");
    Ok(Value::String(format!(
        "{base}/algo/api/v3/user/refresh_token"
    )))
}

/// Port of `qoderLoginUrl` (`open-sse/shared/qoder/constants.js:76`).
pub fn qoder_login_url(region: Value) -> Result<Value, String> {
    match member(&region_kind(&region), |b| b.login) {
        Some(s) => Ok(Value::String(s.into())),
        None => Ok(js_bridge::js::undefined()),
    }
}

/// Port of `qoderWebsiteUrl` (`open-sse/shared/qoder/constants.js:79`).
pub fn qoder_website_url(region: Value) -> Result<Value, String> {
    match member(&region_kind(&region), |b| b.website) {
        Some(s) => Ok(Value::String(s.into())),
        None => Ok(js_bridge::js::undefined()),
    }
}

/// Port of `qoderJobTokenExchangeUrl` (`open-sse/shared/qoder/constants.js:91`).
pub fn qoder_job_token_exchange_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.open_api).unwrap_or("undefined");
    Ok(Value::String(format!("{base}/api/v1/jobToken/exchange")))
}

/// Port of `qoderModelListUrl` (`open-sse/shared/qoder/constants.js:100`).
pub fn qoder_model_list_url(region: Value) -> Result<Value, String> {
    let kind = region_kind(&region);
    let base = member(&kind, |b| b.chat).unwrap_or("undefined");
    Ok(Value::String(format!("{base}/algo/api/v2/model/list")))
}

/// Port of `qoderInferenceBase` (`open-sse/shared/qoder/constants.js:126`).
pub fn qoder_inference_base(credentials: Value, region: Option<Value>) -> Result<Value, String> {
    // `region = QODER_REGION_INTL` default; `null` behaves like intl here
    // because only `=== "cn"` is tested.
    let region = region.unwrap_or_else(|| Value::String(INTL.into()));
    if region == Value::String(CN.into()) {
        return Ok(Value::String(CN_BASES.chat.into()));
    }
    // `credentials?.apiKey || credentials?.accessToken`
    let api_key = prop(&credentials, "apiKey").filter(|v| js_truthy(v));
    let access_token = prop(&credentials, "accessToken").filter(|v| js_truthy(v));
    let raw = api_key.or(access_token);
    if let Some(Value::String(raw_s)) = raw
        && !raw_s.starts_with("pt-")
    {
        if raw_s.starts_with("jt-") {
            return Ok(Value::String(INTL_BASES.chat_alt.into()));
        }
        // `(credentials?.accessToken || "").startsWith("jt-")` — a truthy
        // non-string accessToken has no `.startsWith` → TypeError in JS.
        match access_token {
            Some(Value::String(s)) if s.starts_with("jt-") => {
                return Ok(Value::String(INTL_BASES.chat_alt.into()));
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
    Ok(Value::String(INTL_BASES.chat.into()))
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
    m.insert("max_input_tokens".into(), js_bridge::js::number(180000.0));
    Value::Object(m)
}

/// Port of `getQoderStaticModelConfig` (`open-sse/shared/qoder/constants.js:227`).
pub fn get_qoder_static_model_config(key: Value) -> Result<Value, String> {
    // `QODER_STATIC_MODEL_CONFIGS[key]` — JS coerces the key via
    // ToPropertyKey, so `["smodel"]` hits "smodel" and the original value is
    // preserved in the result's `key` field.
    let prop_key = to_property_key(&key);
    if is_proto_member(&prop_key) {
        // `{ ...Object.prototype|fn, key }` — prototype members have no
        // enumerable own props, so the spread yields only `key`.
        let mut m = Map::new();
        m.insert("key".into(), key);
        return Ok(Value::Object(m));
    }
    let cfg = match prop_key.as_str() {
        "smodel" => Some(static_model_config("smodel", "Sonus")),
        "cmodel" => Some(static_model_config("cmodel", "Cantus")),
        _ => None,
    };
    match cfg {
        Some(mut cfg) => {
            // `{ ...cfg, key }` — the caller's key overwrites `key`.
            if let Value::Object(m) = &mut cfg {
                m.insert("key".into(), key);
            }
            Ok(cfg)
        }
        None => Ok(Value::Null),
    }
}
