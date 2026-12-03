//! Typed domain tests for the qoder-constants real API.

use qoder_constants_rs::{
    QoderRegion, RegionBases, get_qoder_static_model_config, qoder_device_token_url,
    qoder_inference_base, qoder_job_token_exchange_url, qoder_login_url, qoder_model_list_url,
    qoder_open_api_base, qoder_quota_usage_url, qoder_refresh_token_url, qoder_region_bases,
    qoder_region_of, qoder_user_info_url, qoder_website_url,
};
use serde_json::{Value, json};

fn s(v: &str) -> Value {
    Value::String(v.into())
}

#[test]
fn region_bases_cn_and_intl() {
    assert_eq!(qoder_region_bases(&s("cn")), Some(RegionBases::CN));
    assert_eq!(qoder_region_bases(&s("intl")), Some(RegionBases::INTL));
    // Unknown keys fall back to intl.
    assert_eq!(qoder_region_bases(&s("mars")), Some(RegionBases::INTL));
    assert_eq!(qoder_region_bases(&Value::Null), Some(RegionBases::INTL));
    // ToPropertyKey coercion: ["cn"] → "cn".
    assert_eq!(qoder_region_bases(&json!(["cn"])), Some(RegionBases::CN));
    // Prototype-member keys hit the inherited member → None.
    assert_eq!(qoder_region_bases(&s("__proto__")), None);
    assert_eq!(qoder_region_bases(&s("constructor")), None);
    assert_eq!(qoder_region_bases(&s("toString")), None);
}

#[test]
fn region_bases_to_value_shape() {
    let v = RegionBases::INTL.to_value();
    assert_eq!(v["chat"], s("https://api3.qoder.sh"));
    assert_eq!(v["chatAlt"], s("https://api2.qoder.sh"));
    assert_eq!(v["openApi"], s("https://openapi.qoder.sh"));
    assert_eq!(v["center"], s("https://center.qoder.sh"));
    assert_eq!(v["login"], s("https://qoder.com/device/selectAccounts"));
    assert_eq!(v["website"], s("https://qoder.com"));
}

#[test]
fn region_of_is_strict() {
    assert_eq!(qoder_region_of(&s("qoder-cn")), QoderRegion::Cn);
    assert_eq!(qoder_region_of(&s("qoder-cn ")), QoderRegion::Intl);
    assert_eq!(qoder_region_of(&json!(["qoder-cn"])), QoderRegion::Intl);
    assert_eq!(qoder_region_of(&Value::Null), QoderRegion::Intl);
    assert_eq!(qoder_region_of(&json!(0)), QoderRegion::Intl);
}

#[test]
fn url_functions() {
    assert_eq!(
        qoder_device_token_url(&s("cn")),
        "https://openapi.qoder.com.cn/api/v1/deviceToken/poll"
    );
    assert_eq!(
        qoder_user_info_url(&s("intl")),
        "https://openapi.qoder.sh/api/v1/userinfo"
    );
    assert_eq!(
        qoder_quota_usage_url(&s("cn")),
        "https://openapi.qoder.com.cn/api/v2/quota/usage"
    );
    assert_eq!(
        qoder_refresh_token_url(&s("cn")),
        "https://gateway.qoder.com.cn/algo/api/v3/user/refresh_token"
    );
    assert_eq!(
        qoder_job_token_exchange_url(&s("intl")),
        "https://openapi.qoder.sh/api/v1/jobToken/exchange"
    );
    assert_eq!(
        qoder_model_list_url(&s("cn")),
        "https://gateway.qoder.com.cn/algo/api/v2/model/list"
    );
    // Direct-member functions return Option (None = JS undefined).
    assert_eq!(
        qoder_open_api_base(&s("cn")),
        Some("https://openapi.qoder.com.cn")
    );
    assert_eq!(
        qoder_login_url(&s("intl")),
        Some("https://qoder.com/device/selectAccounts")
    );
    assert_eq!(qoder_website_url(&s("cn")), Some("https://qoder.com.cn"));
    // Prototype hit: member functions → None, interpolating ones → "undefined/...".
    assert_eq!(qoder_open_api_base(&s("__proto__")), None);
    assert_eq!(qoder_login_url(&s("hasOwnProperty")), None);
    assert_eq!(
        qoder_device_token_url(&s("__proto__")),
        "undefined/api/v1/deviceToken/poll"
    );
    assert_eq!(
        qoder_model_list_url(&s("valueOf")),
        "undefined/algo/api/v2/model/list"
    );
}

#[test]
fn inference_base_region_and_tokens() {
    // CN region wins regardless of credentials.
    assert_eq!(
        qoder_inference_base(&Value::Null, Some(&s("cn"))).unwrap(),
        "https://gateway.qoder.com.cn"
    );
    // jt- apiKey → api2 (intl only).
    assert_eq!(
        qoder_inference_base(&json!({"apiKey": "jt-abc"}), None).unwrap(),
        "https://api2.qoder.sh"
    );
    // pt- apiKey falls through to api3.
    assert_eq!(
        qoder_inference_base(&json!({"apiKey": "pt-abc"}), None).unwrap(),
        "https://api3.qoder.sh"
    );
    // apiKey non-jt but accessToken jt- → api2.
    assert_eq!(
        qoder_inference_base(
            &json!({"apiKey": "sk-1", "accessToken": "jt-xyz"}),
            Some(&Value::Null)
        )
        .unwrap(),
        "https://api2.qoder.sh"
    );
    // dt- device token → api3.
    assert_eq!(
        qoder_inference_base(&json!({"apiKey": "dt-abc"}), None).unwrap(),
        "https://api3.qoder.sh"
    );
    // accessToken truthy non-string → TypeError (only reached when the
    // effective raw token is a non-pt string).
    assert!(qoder_inference_base(&json!({"apiKey": "abc", "accessToken": 5}), None).is_err());
    // Falsy accessToken → "" → no throw.
    assert_eq!(
        qoder_inference_base(&json!({"apiKey": "abc", "accessToken": ""}), None).unwrap(),
        "https://api3.qoder.sh"
    );
}

#[test]
fn static_model_config() {
    let smodel = get_qoder_static_model_config(&s("smodel")).unwrap();
    assert_eq!(smodel["key"], s("smodel"));
    assert_eq!(smodel["display_name"], s("Sonus"));
    assert_eq!(smodel["is_vl"], Value::Bool(true));
    assert_eq!(smodel["is_reasoning"], Value::Bool(true));
    assert_eq!(smodel["max_input_tokens"], json!(180000));
    assert_eq!(smodel["format"], s("openai"));

    let cmodel = get_qoder_static_model_config(&s("cmodel")).unwrap();
    assert_eq!(cmodel["display_name"], s("Cantus"));

    // Caller's key echoed verbatim — array key coerces via ToPropertyKey.
    let keyed = get_qoder_static_model_config(&json!(["smodel"])).unwrap();
    assert_eq!(keyed["key"], json!(["smodel"]));
    assert_eq!(keyed["display_name"], s("Sonus"));

    // Prototype-member key → {key} only.
    let proto = get_qoder_static_model_config(&s("__proto__")).unwrap();
    assert_eq!(proto, json!({"key": "__proto__"}));

    // Unknown keys → null.
    assert_eq!(get_qoder_static_model_config(&s("gpt-4")), None);
    assert_eq!(get_qoder_static_model_config(&Value::Null), None);
}
