//! Pure core of `src/app/api/auth/status/route.js`: response
//! shaping from already-fetched `settings` + `session`
//! (`route.js:13-48`) and the catch fallback (`route.js:50-68`).
//! `isOidcConfigured`/`isSamlConfigured` (IO-adjacent config checks)
//! and the settings/session/cookie reads stay JS — their results
//! are passed in.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// JS `String(v || "").trim()`: falsy (null/absent/`false`/`0`/`""`)
/// becomes `""`; strings are trimmed; other truthy scalars use
/// their JS string form.
fn trimmed(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => String::new(),
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) if n.as_f64() == Some(0.0) => String::new(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(true)) => "true".to_string(),
        Some(_) => String::new(),
    }
}

/// JS `v || fallback` for string settings: falsy values fall back.
fn or_str<'a>(v: Option<&'a Value>, fallback: &'a str) -> &'a str {
    match v {
        Some(Value::String(s)) if !s.is_empty() => s,
        _ => fallback,
    }
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(_) => true,
    }
}

/// Response shaping (`route.js:13-48`). `oidc_configured` /
/// `saml_configured` are the JS-side `isOidcConfigured(settings)` /
/// `isSamlConfigured(settings)` verdicts.
pub fn shape_auth_status(
    settings: &Value,
    session: Option<&Value>,
    oidc_configured: bool,
    saml_configured: bool,
) -> Value {
    let require_login = settings.get("requireLogin") != Some(&Value::Bool(false));
    let auth_mode = or_str(settings.get("authMode"), "password");
    let sso_type = or_str(settings.get("ssoType"), "oidc");

    let oidc_name = trimmed(session.and_then(|s| s.get("oidcName")));
    let oidc_email = trimmed(session.and_then(|s| s.get("oidcEmail")));
    let saml_name = trimmed(session.and_then(|s| s.get("samlName")));
    let saml_email = trimmed(session.and_then(|s| s.get("samlEmail")));

    let session_saml = session.and_then(|s| s.get("saml"));
    let session_oidc = session.and_then(|s| s.get("oidc"));

    // route.js:21-26 pick first non-empty, then role labels.
    let display_name = if !saml_name.is_empty() {
        saml_name.clone()
    } else if !saml_email.is_empty() {
        saml_email.clone()
    } else if !oidc_name.is_empty() {
        oidc_name.clone()
    } else if !oidc_email.is_empty() {
        oidc_email.clone()
    } else if truthy(session_saml) {
        "SAML user".to_string()
    } else if truthy(session_oidc) {
        "OIDC user".to_string()
    } else {
        "Password user".to_string()
    };

    // route.js:28
    let login_method = if truthy(session_saml) {
        "SAML"
    } else if truthy(session_oidc) {
        "OIDC"
    } else {
        "Password"
    };

    // route.js:35,37 `(v || default).trim() || default`
    let oidc_label = {
        let t = or_str(settings.get("oidcLoginLabel"), "Sign in with OIDC").trim();
        if t.is_empty() { "Sign in with OIDC" } else { t }
    };
    let saml_label = {
        let t = or_str(settings.get("samlLoginLabel"), "Sign in with SAML SSO").trim();
        if t.is_empty() { "Sign in with SAML SSO" } else { t }
    };

    let or_null = |s: &str| -> Value {
        if s.is_empty() {
            Value::Null
        } else {
            Value::String(s.to_string())
        }
    };

    let mut m = Map::new();
    m.insert("requireLogin".into(), Value::Bool(require_login));
    m.insert("authMode".into(), Value::String(auth_mode.to_string()));
    m.insert("ssoType".into(), Value::String(sso_type.to_string()));
    m.insert("oidcConfigured".into(), Value::Bool(oidc_configured));
    m.insert("oidcLoginLabel".into(), Value::String(oidc_label.to_string()));
    m.insert("samlConfigured".into(), Value::Bool(saml_configured));
    m.insert("samlLoginLabel".into(), Value::String(saml_label.to_string()));
    m.insert("hasPassword".into(), Value::Bool(truthy(settings.get("password"))));
    m.insert("displayName".into(), Value::String(display_name));
    m.insert("loginMethod".into(), Value::String(login_method.to_string()));
    m.insert("authenticated".into(), Value::Bool(truthy(session)));
    m.insert("oidcName".into(), or_null(&oidc_name));
    m.insert("oidcEmail".into(), or_null(&oidc_email));
    m.insert("oidcLogin".into(), Value::Bool(truthy(session_oidc)));
    m.insert("samlName".into(), or_null(&saml_name));
    m.insert("samlEmail".into(), or_null(&saml_email));
    m.insert("samlLogin".into(), Value::Bool(truthy(session_saml)));
    Value::Object(m)
}

/// Catch fallback (`route.js:50-68`): fixed `"Password user"` shape.
pub fn shape_auth_status_fallback() -> Value {
    json!({
        "requireLogin": true,
        "authMode": "password",
        "ssoType": "oidc",
        "oidcConfigured": false,
        "oidcLoginLabel": "Sign in with OIDC",
        "samlConfigured": false,
        "samlLoginLabel": "Sign in with SAML SSO",
        "hasPassword": false,
        "displayName": "Password user",
        "loginMethod": "Password",
        "authenticated": false,
        "oidcName": null,
        "oidcEmail": null,
        "oidcLogin": false,
        "samlName": null,
        "samlEmail": null,
        "samlLogin": false,
    })
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB/cookie IO) stays JS".to_string())
}
