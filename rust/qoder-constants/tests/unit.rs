//! Typed domain tests for the Qoder constants API.

use qoder_constants_rs::{
    CN_BASES, Credentials, Endpoint, INTL_BASES, Region, StaticModelKey, inference_base, login_url,
    open_api_base, region_bases, region_of, static_model_config,
};
use serde_json::{Value, json};

#[test]
fn region_detection_is_exact_string_equality() {
    assert_eq!(region_of("qoder-cn"), Region::Cn);
    for other in ["qoder", "qoder-cn ", "", "QODER-CN"] {
        assert_eq!(region_of(other), Region::Intl, "{other}");
    }
    assert_eq!(Region::from_key("cn"), Region::Cn);
    assert_eq!(Region::from_key("CN"), Region::Intl);
    assert_eq!(Region::from_key("toString"), Region::Intl);
    assert_eq!(Region::Intl.as_str(), "intl");
    assert_eq!(Region::Cn.to_string(), "cn");
}

#[test]
fn region_bases_and_endpoints() {
    let intl = region_bases(Region::Intl);
    assert_eq!(intl.chat, "https://api3.qoder.sh");
    assert_eq!(intl.chat_alt, "https://api2.qoder.sh");
    assert_eq!(intl.open_api, "https://openapi.qoder.sh");
    assert_eq!(intl.center, "https://center.qoder.sh");
    assert_eq!(login_url(Region::Cn), CN_BASES.login);
    assert_eq!(open_api_base(Region::Cn), "https://openapi.qoder.com.cn");
    assert_eq!(
        Endpoint::RefreshToken.url(Region::Intl),
        "https://center.qoder.sh/algo/api/v3/user/refresh_token"
    );
    assert_eq!(
        Endpoint::ModelList.url(Region::Cn),
        "https://gateway.qoder.com.cn/algo/api/v2/model/list"
    );
    assert_eq!(
        Endpoint::DeviceToken.url(Region::Intl),
        "https://openapi.qoder.sh/api/v1/deviceToken/poll"
    );
    assert_eq!(
        INTL_BASES.to_value()["chatAlt"],
        json!("https://api2.qoder.sh")
    );
}

#[test]
fn unknown_region_key_falls_back_to_intl() {
    for key in ["x", "", "CN", "__proto__", "constructor"] {
        let region = Region::from_key(key);
        assert_eq!(region, Region::Intl, "{key}");
        assert_eq!(region.bases().chat, INTL_BASES.chat);
    }
}

#[test]
fn inference_base_selects_job_token_alternate() {
    let jt = Credentials {
        access_token: Some("jt-abc".into()),
        ..Credentials::default()
    };
    assert_eq!(inference_base(&jt, None), INTL_BASES.chat_alt);
    let dt = Credentials {
        access_token: Some("dt-abc".into()),
        ..Credentials::default()
    };
    assert_eq!(inference_base(&dt, None), INTL_BASES.chat);
    assert_eq!(inference_base(&jt, Some(Region::Cn)), CN_BASES.chat);
    assert_eq!(inference_base(&dt, Some(Region::Cn)), CN_BASES.chat);
}

#[test]
fn inference_base_api_key_and_pt_fallback() {
    let pt = Credentials {
        api_key: Some("pt-abc".into()),
        access_token: Some("jt-abc".into()),
    };
    // A truthy apiKey shadows jt- accessToken; pt- stays on api3.
    assert_eq!(inference_base(&pt, None), INTL_BASES.chat);
    let api_jt = Credentials {
        api_key: Some("jt-key".into()),
        ..Credentials::default()
    };
    assert_eq!(inference_base(&api_jt, None), INTL_BASES.chat_alt);
    let empty_api = Credentials {
        api_key: Some("".into()),
        access_token: Some("jt-abc".into()),
    };
    assert_eq!(inference_base(&empty_api, None), INTL_BASES.chat_alt);
}

#[test]
fn credentials_from_plain_json() {
    let c = Credentials::from_value(&json!({"apiKey": 0, "accessToken": "jt-x"})).unwrap();
    assert_eq!(c.api_key, None);
    assert_eq!(c.access_token.as_deref(), Some("jt-x"));
    let c = Credentials::from_value(&json!({"$undefined": true})).unwrap();
    assert_eq!(c, Credentials::default());
    let c = Credentials::from_value(&json!(["x"])).unwrap();
    assert_eq!(c, Credentials::default());
    assert!(Credentials::from_value(&json!({"accessToken": 42})).is_err());
}

#[test]
fn static_model_config_is_a_fresh_block_with_caller_key() {
    assert_eq!(
        StaticModelKey::from_key("smodel"),
        Some(StaticModelKey::Sonus)
    );
    assert_eq!(
        StaticModelKey::from_key("cmodel"),
        Some(StaticModelKey::Cantus)
    );
    assert_eq!(StaticModelKey::from_key("toString"), None);
    let cfg = static_model_config(&Value::from("smodel")).unwrap();
    assert_eq!(cfg.to_value()["display_name"], json!("Sonus"));
    assert_eq!(cfg.to_value()["max_input_tokens"], json!(180000));
    assert_eq!(cfg.format, json!("openai"));
    assert_eq!(cfg.source, json!("system"));
    assert_eq!(cfg.is_vl, json!(true));
    assert_eq!(cfg.is_reasoning, json!(true));
    let cfg = static_model_config(&Value::from("cmodel")).unwrap();
    assert_eq!(cfg.to_value()["display_name"], json!("Cantus"));
    assert_eq!(cfg.to_value()["key"], json!("cmodel"));
    assert_eq!(static_model_config(&Value::from("x")), None);
    assert_eq!(static_model_config(&Value::Null), None);
}
