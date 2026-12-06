//! The Rust port of `src/lib/auth/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            !is_undef(v)
        }
    }
}

/// A `{"$function": name}` marker — the wire shape recordings use for a JS
/// function value (same convention as `rust/embedding-providers`).
fn func_marker(name: &str) -> Value {
    json!({ "$function": name })
}

fn is_func_marker(v: &Value) -> Option<String> {
    v.as_object().and_then(|o| {
        if o.len() == 1 {
            o.get("$function")?.as_str().map(str::to_string)
        } else {
            None
        }
    })
}

fn proto_fn(name: &str) -> Value {
    func_marker(name)
}

/// Prototype members reachable through `obj[key]` on primitives and plain
/// objects. Only names that can collide with real lookups are needed; the
/// tables list the standard built-ins whose `.name` equals the key (except
/// `constructor`, whose function name is the constructor's).
fn object_proto_get(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => proto_fn("Object"),
        "toString"
        | "toLocaleString"
        | "valueOf"
        | "hasOwnProperty"
        | "isPrototypeOf"
        | "propertyIsEnumerable"
        | "__defineGetter__"
        | "__defineSetter__"
        | "__lookupGetter__"
        | "__lookupSetter__" => proto_fn(key),
        "__proto__" => json!({}),
        _ => return None,
    })
}

fn array_proto_get(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => proto_fn("Array"),
        "length" => json!(0),
        "at" | "concat" | "copyWithin" | "entries" | "every" | "fill" | "filter" | "find"
        | "findIndex" | "findLast" | "findLastIndex" | "flat" | "flatMap" | "forEach"
        | "includes" | "indexOf" | "join" | "keys" | "lastIndexOf" | "map" | "pop" | "push"
        | "reduce" | "reduceRight" | "reverse" | "shift" | "slice" | "some" | "sort" | "splice"
        | "toLocaleString" | "toReversed" | "toSorted" | "toSpliced" | "toString" | "unshift"
        | "values" | "with" | "group" | "groupToMap" => proto_fn(key),
        _ => return None,
    })
}

fn string_proto_get(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => proto_fn("String"),
        "length" => json!(0),
        "anchor" | "at" | "big" | "blink" | "bold" | "charAt" | "charCodeAt" | "codePointAt"
        | "concat" | "endsWith" | "fixed" | "fontcolor" | "fontsize" | "includes" | "indexOf"
        | "isWellFormed" | "italics" | "lastIndexOf" | "link" | "localeCompare" | "match"
        | "matchAll" | "normalize" | "padEnd" | "padStart" | "repeat" | "replace"
        | "replaceAll" | "search" | "slice" | "small" | "split" | "strike" | "sub" | "substr"
        | "substring" | "sup" | "toLocaleLowerCase" | "toLocaleUpperCase" | "toLowerCase"
        | "toString" | "toUpperCase" | "toWellFormed" | "trim" | "trimEnd" | "trimStart"
        | "valueOf" => proto_fn(key),
        _ => return None,
    })
}

fn number_proto_get(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => proto_fn("Number"),
        "toExponential" | "toFixed" | "toLocaleString" | "toPrecision" | "toString" | "valueOf" => {
            proto_fn(key)
        }
        _ => return None,
    })
}

fn bool_proto_get(key: &str) -> Option<Value> {
    Some(match key {
        "constructor" => proto_fn("Boolean"),
        "toString" | "valueOf" => proto_fn(key),
        _ => return None,
    })
}

/// Canonical array-index check: `"0"`, `"1"`, … but not `"01"` or `"-0"`.
fn array_index(key: &str) -> Option<usize> {
    if key.is_empty() || (key.len() > 1 && key.starts_with('0')) {
        return None;
    }
    if !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    key.parse::<usize>().ok().filter(|&i| i < u32::MAX as usize)
}

/// JS `v[key]` property read including primitive boxing and the prototype
/// chain (the subset JSON-representable inputs can reach). `undefined` own
/// values read as absent.
fn js_get(v: &Value, key: &str) -> Option<Value> {
    match v {
        Value::Object(m) => {
            if let Some(x) = m.get(key) {
                return if is_undef(x) { None } else { Some(x.clone()) };
            }
            object_proto_get(key)
        }
        Value::Array(a) => {
            if let Some(i) = array_index(key) {
                return a.get(i).map(|x| {
                    if is_undef(x) {
                        js_bridge::js::undefined()
                    } else {
                        x.clone()
                    }
                });
            }
            if key == "length" {
                return Some(json!(a.len()));
            }
            array_proto_get(key)
        }
        Value::String(s) => {
            // String exotic object: canonical indices and `length` first.
            if let Some(i) = array_index(key) {
                // UTF-16 code-unit indexing, not bytes/chars.
                let units: Vec<u16> = s.encode_utf16().collect();
                return units.get(i).map(|&u| js_bridge::js::utf16_string(&[u]));
            }
            if key == "length" {
                return Some(json!(s.encode_utf16().count()));
            }
            string_proto_get(key)
        }
        Value::Number(_) => number_proto_get(key),
        Value::Bool(_) => bool_proto_get(key),
        _ => None,
    }
}

/// JS `String(v)` / template-literal coercion (subset: no Map/Set/Date/BigInt).
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    if let Some(name) = is_func_marker(v) {
        // V8 native-function source shape.
        return format!("function {name}() {{ [native code] }}");
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() || is_undef(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(x) = js_bridge::js::as_number(v) {
                    return js_bridge::js::number_to_string(x);
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// `EXPR || ""` then `.trim()`: falsy input yields `""`; a truthy non-string
/// has no `.trim` and throws a TypeError whose message names `err_expr`.
fn trim_or_empty(v: Option<&Value>, err_expr: &str) -> Result<String, String> {
    let v = match v {
        Some(v) if !is_undef(v) && js_truthy(v) => v,
        _ => return Ok(String::new()),
    };
    match v {
        Value::String(s) => Ok(s.trim().to_string()),
        _ => Err(format!("TypeError: {err_expr}.trim is not a function")),
    }
}

/// `(value || "").trim().replace(/\/+$/, "")` — the `trimTrailingSlashes`
/// helper (`value` is its parameter name).
fn trim_trailing_slashes(v: Option<&Value>) -> Result<String, String> {
    Ok(trim_or_empty(v, "(value || \"\")")?
        .trim_end_matches('/')
        .to_string())
}

/// `fn (x = {})` default parameter: `undefined` (the `$undefined` marker)
/// becomes `{}`; `null` stays `null`.
fn default_empty_object(v: Value) -> Value {
    if is_undef(&v) { json!({}) } else { v }
}

// ---------------------------------------------------------------------------
// dashboardSession.js — all IO/crypto, kept in JS.
// ---------------------------------------------------------------------------

/// Port of `createDashboardAuthToken` — js_only (jose SignJWT + fs/env secret).
pub async fn create_dashboard_auth_token(
    claims: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &claims;
    Err(
        "js_only: createDashboardAuthToken signs a jose HS256 JWT with a fs/env-loaded secret"
            .into(),
    )
}

/// Port of `verifyDashboardAuthToken` — js_only (jose jwtVerify).
pub async fn verify_dashboard_auth_token(
    token: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &token;
    Err("js_only: verifyDashboardAuthToken verifies via jose jwtVerify".into())
}

/// Port of `getDashboardAuthSession` — js_only (jose jwtVerify).
pub async fn get_dashboard_auth_session(
    token: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &token;
    Err("js_only: getDashboardAuthSession verifies via jose jwtVerify".into())
}

/// Port of `setDashboardAuthCookie` — js_only (cookieStore mutation + JWT).
pub async fn set_dashboard_auth_cookie(
    cookie_store: &mut serde_json::Value,
    request: serde_json::Value,
    claims: Option<serde_json::Value>,
) -> Result<(), String> {
    let _ = (&cookie_store, &request, &claims);
    Err("js_only: setDashboardAuthCookie mutates cookieStore and signs a JWT".into())
}

/// Port of `clearDashboardAuthCookie` — js_only (cookieStore mutation).
pub fn clear_dashboard_auth_cookie(cookie_store: &mut serde_json::Value) -> Result<(), String> {
    let _ = &cookie_store;
    Err("js_only: clearDashboardAuthCookie mutates cookieStore".into())
}

// ---------------------------------------------------------------------------
// loginLimiter.js — module state, kept in JS.
// ---------------------------------------------------------------------------

/// Port of `checkLock` — js_only (module-level `attempts` Map).
pub fn check_lock(ip: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &ip;
    Err("js_only: checkLock reads the module-level attempts Map".into())
}

/// Port of `recordFail` — js_only (module-level `attempts` Map).
pub fn record_fail(ip: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &ip;
    Err("js_only: recordFail reads/writes the module-level attempts Map".into())
}

// ---------------------------------------------------------------------------
// oidc.js
// ---------------------------------------------------------------------------

/// Port of `isOidcConfigured` (`src/lib/auth/oidc.js:43`).
pub fn is_oidc_configured(settings: serde_json::Value) -> Result<serde_json::Value, String> {
    let issuer = trim_trailing_slashes(js_get(&settings, "oidcIssuerUrl").as_ref())?;
    let client_id = trim_or_empty(
        js_get(&settings, "oidcClientId").as_ref(),
        "(settings?.oidcClientId || \"\")",
    )?;
    let client_secret = trim_or_empty(
        js_get(&settings, "oidcClientSecret").as_ref(),
        "(settings?.oidcClientSecret || \"\")",
    )?;
    Ok(Value::Bool(
        !issuer.is_empty() && !client_id.is_empty() && !client_secret.is_empty(),
    ))
}

/// Port of `getOidcRuntimeConfig` — js_only (getSettings/SQLite).
pub async fn get_oidc_runtime_config() -> Result<serde_json::Value, String> {
    Err("js_only: getOidcRuntimeConfig awaits getSettings() (SQLite IO)".into())
}

/// Port of `fetchOidcDiscovery` — js_only (fetch network IO).
pub async fn fetch_oidc_discovery(
    issuer_url: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &issuer_url;
    Err("js_only: fetchOidcDiscovery performs fetch()".into())
}

/// JS `new URL(input)`: ToString the input, WHATWG-parse, `Invalid URL` on
/// failure.
fn js_url_parse(input: &Value) -> Result<url::Url, String> {
    url::Url::parse(&js_to_string(input)).map_err(|_| "TypeError: Invalid URL".to_string())
}

/// Serialize query pairs exactly like `URL.searchParams` does
/// (application/x-www-form-urlencoded).
fn serialize_query(pairs: &[(String, String)]) -> String {
    let mut ser = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        ser.append_pair(k, v);
    }
    ser.finish()
}

/// Port of `buildOidcAuthorizationUrl` (`src/lib/auth/oidc.js:88`).
pub fn build_oidc_authorization_url(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    const DEFAULT_SCOPES: &str = "openid profile email";
    // Destructuring `undefined`/`null` throws before any URL work.
    if is_undef(&arg0) {
        return Err(
            "TypeError: Cannot destructure property 'authorizationEndpoint' of 'undefined' as it is undefined."
                .to_string(),
        );
    }
    if arg0.is_null() {
        return Err(
            "TypeError: Cannot destructure property 'authorizationEndpoint' of 'object null' as it is null."
                .to_string(),
        );
    }
    // Destructured properties read through the prototype chain too
    // (`({authorizationEndpoint} = "x")` boxes the string).
    let get = |k: &str| js_get(&arg0, k);
    let authorization_endpoint = get("authorizationEndpoint");
    let client_id = get("clientId");
    let redirect_uri = get("redirectUri");
    let scopes = get("scopes");
    let state = get("state");
    let nonce = get("nonce");
    let code_challenge = get("codeChallenge");

    // `new URL(authorizationEndpoint)` — absent/`undefined` ToStrings to
    // "undefined" and fails to parse.
    let mut url = match &authorization_endpoint {
        Some(v) => js_url_parse(v)?,
        None => js_url_parse(&Value::String("undefined".to_string()))?,
    };

    // `normalizeScopes`: `(value || DEFAULT_SCOPES).trim() || DEFAULT_SCOPES`.
    // `scopes = DEFAULT_SCOPES` applies only for `undefined`.
    let scopes_eff = match scopes {
        Some(v) if !is_undef(&v) => v,
        _ => Value::String(DEFAULT_SCOPES.to_string()),
    };
    let scope_val = {
        let inner = if js_truthy(&scopes_eff) {
            match &scopes_eff {
                Value::String(_) => js_to_string(&scopes_eff),
                _ => {
                    return Err(
                        "TypeError: (value || DEFAULT_SCOPES).trim is not a function".to_string(),
                    );
                }
            }
        } else {
            DEFAULT_SCOPES.to_string()
        };
        let trimmed = inner.trim();
        if trimmed.is_empty() {
            DEFAULT_SCOPES.to_string()
        } else {
            trimmed.to_string()
        }
    };

    // `url.searchParams.set(k, v)` ×8 in source order. `set` replaces the
    // first occurrence in place and drops later duplicates; absent keys are
    // appended. Values are ToString'd; absent params are `undefined`.
    let mut pairs: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let undef_str = "undefined".to_string();
    let tostr = |v: &Option<Value>| {
        v.as_ref()
            .filter(|x| !is_undef(x))
            .map(js_to_string)
            .unwrap_or_else(|| undef_str.clone())
    };
    let sets: [(&str, String); 8] = [
        ("response_type", "code".to_string()),
        ("client_id", tostr(&client_id)),
        ("redirect_uri", tostr(&redirect_uri)),
        ("scope", scope_val),
        ("state", tostr(&state)),
        ("nonce", tostr(&nonce)),
        ("code_challenge", tostr(&code_challenge)),
        ("code_challenge_method", "S256".to_string()),
    ];
    for (name, value) in sets {
        if let Some(pos) = pairs.iter().position(|(k, _)| k == name) {
            pairs[pos].1 = value;
            let mut seen = false;
            pairs.retain(|(k, _)| {
                if k == name {
                    if seen {
                        return false;
                    }
                    seen = true;
                }
                true
            });
        } else {
            pairs.push((name.to_string(), value));
        }
    }
    let query = serialize_query(&pairs);
    url.set_query(if query.is_empty() {
        None
    } else {
        Some(query.as_str())
    });
    Ok(Value::String(url.to_string()))
}

/// Port of `exchangeOidcCode` — js_only (fetch token endpoint).
pub async fn exchange_oidc_code(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &arg0;
    Err("js_only: exchangeOidcCode POSTs to the OIDC token endpoint via fetch".into())
}

/// Port of `probeOidcClientSecret` — js_only (fetch token endpoint).
pub async fn probe_oidc_client_secret(
    arg0: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &arg0;
    Err("js_only: probeOidcClientSecret POSTs to the OIDC token endpoint via fetch".into())
}

/// Port of `verifyOidcIdToken` — js_only (jose remote JWKS verify).
pub async fn verify_oidc_id_token(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &arg0;
    Err("js_only: verifyOidcIdToken verifies via jose createRemoteJWKSet/jwtVerify".into())
}

/// Port of `pickOidcDisplayName` (`src/lib/auth/oidc.js:228`).
pub fn pick_oidc_display_name(payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let payload = default_empty_object(payload);
    if payload.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'preferred_username')".to_string(),
        );
    }
    for key in ["preferred_username", "email", "name", "given_name", "sub"] {
        if let Some(v) = js_get(&payload, key).filter(js_truthy) {
            return Ok(v);
        }
    }
    Ok(Value::String("OIDC user".to_string()))
}

/// Port of `pickOidcEmail` (`src/lib/auth/oidc.js:232`).
pub fn pick_oidc_email(payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let payload = default_empty_object(payload);
    if payload.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'email')".to_string());
    }
    match js_get(&payload, "email") {
        Some(v) if js_truthy(&v) => Ok(v),
        _ => Ok(Value::String(String::new())),
    }
}

// ---------------------------------------------------------------------------
// saml.js
// ---------------------------------------------------------------------------

/// Port of `formatX509Certificate` (`src/lib/auth/saml.js:9`).
pub fn format_x509_certificate(cert_str: String) -> Result<String, String> {
    if cert_str.is_empty() {
        return Ok(String::new());
    }
    // Strip PEM armor (case-insensitive), then every char outside the base64
    // alphabet. Both steps are ASCII-only so byte ops are exact.
    let armor = regex::Regex::new(r"(?i)-----BEGIN CERTIFICATE-----|-----END CERTIFICATE-----")
        .map_err(|e| e.to_string())?;
    let stripped = armor.replace_all(&cert_str, "");
    let mut clean = String::with_capacity(stripped.len());
    for c in stripped.chars() {
        if c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' {
            clean.push(c);
        }
    }
    if clean.is_empty() {
        return Ok(String::new());
    }
    let mut out = String::from("-----BEGIN CERTIFICATE-----\n");
    for (i, chunk) in clean.as_bytes().chunks(64).enumerate() {
        if i > 0 {
            out.push('\n');
        }
        // INFALLIBLE: `clean` only holds ASCII.
        out.push_str(std::str::from_utf8(chunk).unwrap_or(""));
    }
    out.push_str("\n-----END CERTIFICATE-----");
    Ok(out)
}

/// Port of `isSamlConfigured` (`src/lib/auth/saml.js:27`).
pub fn is_saml_configured(settings: serde_json::Value) -> Result<bool, String> {
    let entry = js_get(&settings, "samlEntryPoint");
    let cert = js_get(&settings, "samlCert");
    Ok(entry.as_ref().is_some_and(js_truthy) && cert.as_ref().is_some_and(js_truthy))
}

/// Port of `getSamlRuntimeConfig` — js_only (getSettings/SQLite).
pub async fn get_saml_runtime_config() -> Result<serde_json::Value, String> {
    Err("js_only: getSamlRuntimeConfig awaits getSettings() (SQLite IO)".into())
}

/// Port of `createSamlInstance` — js_only (@node-saml/node-saml object).
pub fn create_saml_instance(
    settings: serde_json::Value,
    origin: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&settings, &origin);
    Err("js_only: createSamlInstance constructs a @node-saml/node-saml SAML object".into())
}

/// Port of `generateSamlMetadata` — js_only (@node-saml/node-saml).
pub fn generate_saml_metadata(
    origin: String,
    settings: serde_json::Value,
) -> Result<String, String> {
    let _ = (&origin, &settings);
    Err("js_only: generateSamlMetadata calls SAML.generateServiceProviderMetadata".into())
}

/// `Array.isArray(val) ? val[0] : String(val)` — the raw picked value (may be
/// `undefined`, a number, a function marker, …), exactly as JS returns it.
fn pick_value(val: &Value) -> Value {
    if let Value::Array(a) = val {
        a.first()
            .cloned()
            .map(|x| {
                if is_undef(&x) {
                    js_bridge::js::undefined()
                } else {
                    x
                }
            })
            .unwrap_or_else(js_bridge::js::undefined)
    } else {
        Value::String(js_to_string(val))
    }
}

/// Shared claim scan for `pickSamlEmail` and the `pickSamlDisplayName`
/// fallback. `profile`/`settings` are the default-normalized values.
fn saml_pick_email(profile: &Value, settings: &Value) -> Result<Value, String> {
    if settings.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'samlAttributeEmail')".into(),
        );
    }
    // 1. Configured custom attribute — `profile[customAttr]` uses the dynamic
    //    key, so prototype members are reachable.
    if let Some(attr) = js_get(settings, "samlAttributeEmail").filter(js_truthy)
        && let Some(val) = js_get(profile, &js_to_string(&attr)).filter(js_truthy)
    {
        return Ok(pick_value(&val));
    }
    // 2. Common email claims.
    const EMAIL_KEYS: [&str; 9] = [
        "email",
        "emailAddress",
        "mail",
        "nameID",
        "nameId",
        "upn",
        "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/emailaddress",
        "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/nameidentifier",
        "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/upn",
    ];
    for key in EMAIL_KEYS {
        if let Some(val) = js_get(profile, key).filter(js_truthy) {
            return Ok(pick_value(&val));
        }
    }
    // 3. `profile.attributes` fallback.
    if let Some(attrs) = js_get(profile, "attributes").filter(js_truthy) {
        for key in EMAIL_KEYS {
            if let Some(val) = js_get(&attrs, key).filter(js_truthy) {
                return Ok(pick_value(&val));
            }
        }
    }
    Ok(Value::String(String::new()))
}

/// Port of `pickSamlEmail` (`src/lib/auth/saml.js:182`).
pub fn pick_saml_email(
    profile: serde_json::Value,
    settings: serde_json::Value,
) -> Result<Value, String> {
    let profile = default_empty_object(profile);
    if !js_truthy(&profile) {
        return Ok(Value::String(String::new()));
    }
    let settings = default_empty_object(settings);
    saml_pick_email(&profile, &settings)
}

/// Port of `pickSamlDisplayName` (`src/lib/auth/saml.js:231`).
pub fn pick_saml_display_name(
    profile: serde_json::Value,
    settings: serde_json::Value,
) -> Result<Value, String> {
    let profile = default_empty_object(profile);
    if !js_truthy(&profile) {
        return Ok(Value::String(String::new()));
    }
    let settings = default_empty_object(settings);
    if settings.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'samlAttributeName')".into(),
        );
    }

    // 1. Configured custom attribute.
    if let Some(attr) = js_get(&settings, "samlAttributeName").filter(js_truthy)
        && let Some(val) = js_get(&profile, &js_to_string(&attr)).filter(js_truthy)
    {
        return Ok(pick_value(&val));
    }
    // 2. Common name claims.
    const NAME_KEYS: [&str; 6] = [
        "displayName",
        "name",
        "cn",
        "commonName",
        "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/name",
        "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/givenname",
    ];
    for key in NAME_KEYS {
        if let Some(val) = js_get(&profile, key).filter(js_truthy) {
            return Ok(pick_value(&val));
        }
    }
    // 3. `profile.givenName || profile.sn || profile.surname` gate, then
    //    `${givenName || ""} ${sn || surname || ""}`.trim().
    let any_name_part = ["givenName", "sn", "surname"]
        .iter()
        .any(|k| js_get(&profile, k).as_ref().is_some_and(js_truthy));
    if any_name_part {
        let pick = |keys: &[&str]| -> Value {
            for k in keys {
                if let Some(v) = js_get(&profile, k).filter(js_truthy) {
                    return v;
                }
            }
            Value::String(String::new())
        };
        let given = pick(&["givenName"]);
        let surname = pick(&["sn", "surname"]);
        let combined = format!("{} {}", js_to_string(&given), js_to_string(&surname))
            .trim()
            .to_string();
        if !combined.is_empty() {
            return Ok(Value::String(combined));
        }
    }
    // 4. Fallback to email — same normalized args.
    saml_pick_email(&profile, &settings)
}
