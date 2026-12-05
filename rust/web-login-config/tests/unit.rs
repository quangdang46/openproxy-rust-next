//! Typed domain tests for the web-login provider catalog.

use serde_json::{Value, json};
use web_login_config::{
    TokenSourceKind, WEB_LOGIN_CONFIGS, get_web_login_config, get_web_login_config_value,
    list_web_login_providers,
};

#[test]
fn catalog_order_and_ids() {
    assert_eq!(
        list_web_login_providers(),
        vec![
            "grok-web",
            "chatgpt-web",
            "gemini-web",
            "muse-web",
            "deepseek-web",
            "uc-web",
        ]
    );
}

#[test]
fn cookie_sources_and_domains() {
    let grok = get_web_login_config(Some("grok-web")).unwrap();
    assert_eq!(grok.login_url, "https://grok.com/");
    assert_eq!(grok.cookie_domain, ".grok.com");
    assert_eq!(grok.token_sources.len(), 1);
    assert_eq!(grok.token_sources[0].kind, TokenSourceKind::Cookie);
    assert_eq!(grok.token_sources[0].name, "sso");
    assert!(!grok.token_sources[0].optional);

    let chatgpt = get_web_login_config(Some("chatgpt-web")).unwrap();
    assert_eq!(
        chatgpt.token_sources[0].name,
        "__Secure-next-auth.session-token"
    );
}

#[test]
fn optional_sources_are_marked() {
    let gemini = get_web_login_config(Some("gemini-web")).unwrap();
    assert_eq!(gemini.cookie_domain, ".google.com");
    assert!(!gemini.token_sources[0].optional);
    assert!(gemini.token_sources[1].optional);

    let muse = get_web_login_config(Some("muse-web")).unwrap();
    assert_eq!(
        muse.token_sources
            .iter()
            .filter(|s| s.optional)
            .map(|s| s.name)
            .collect::<Vec<_>>(),
        vec!["hatch_gw", "hatch_vml", "hatch_native_auth_device"]
    );
}

#[test]
fn deepseek_local_storage_and_validator_marker() {
    let deepseek = get_web_login_config(Some("deepseek-web")).unwrap();
    assert_eq!(deepseek.login_url, "https://chat.deepseek.com/sign_in");
    assert_eq!(deepseek.credential_from, Some("localStorageValue"));
    assert_eq!(deepseek.validate_token, Some("validateToken"));
    assert_eq!(
        deepseek.token_sources[0].kind,
        TokenSourceKind::LocalStorage
    );
    assert_eq!(deepseek.token_sources[0].name, "userToken");

    let value = deepseek.to_value();
    assert_eq!(
        value["validateToken"],
        json!({ "$function": "validateToken" })
    );
    assert_eq!(value["credentialFrom"], json!("localStorageValue"));
}

#[test]
fn uc_web_cookie_validator_marker() {
    let uc = get_web_login_config(Some("uc-web")).unwrap();
    assert_eq!(uc.token_sources[0].name, "__client");
    assert_eq!(uc.token_sources[1].name, "__client_uat");
    assert_eq!(uc.token_sources[1].validate_cookie, Some("validateCookie"));
    assert_eq!(
        uc.to_value()["tokenSources"][1]["validateCookie"],
        json!({ "$function": "validateCookie" })
    );
}

#[test]
fn serialized_key_order_matches_js_object() {
    let keys = WEB_LOGIN_CONFIGS
        .iter()
        .map(|(_, cfg)| {
            cfg.to_value()
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(keys[0], vec!["loginUrl", "cookieDomain", "tokenSources"]);
    assert_eq!(
        keys[4],
        vec![
            "loginUrl",
            "cookieDomain",
            "tokenSources",
            "credentialFrom",
            "validateToken"
        ]
    );
    assert_eq!(
        get_web_login_config(Some("grok-web"))
            .unwrap()
            .token_sources[0]
            .to_value(),
        json!({"type": "cookie", "name": "sso"})
    );
}

#[test]
fn misses_and_prototype_members() {
    assert_eq!(get_web_login_config(None), None);
    for miss in ["x", "", "GROK-WEB", " constructor", "prototype", "watch"] {
        assert_eq!(get_web_login_config(Some(miss)), None, "{miss}");
        assert_eq!(
            get_web_login_config_value(Some(&Value::String(miss.into()))),
            Value::Null,
            "{miss}"
        );
    }
    assert_eq!(
        get_web_login_config_value(Some(&Value::String("constructor".into()))),
        json!({"$function": "Object"})
    );
    assert_eq!(
        get_web_login_config_value(Some(&Value::String("__proto__".into()))),
        json!({})
    );
    assert_eq!(
        get_web_login_config_value(Some(&Value::String("toString".into()))),
        json!({"$function": "toString"})
    );
    assert_eq!(get_web_login_config_value(None), Value::Null);
}
