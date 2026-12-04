//! The Rust port of `src/lib/db/repos/settingsRepo.js`.
//!
//! Only `mergeWithDefaults` is ported; `getSettings`, `updateSettings`,
//! `isCloudEnabled`, `getCloudUrl`, `exportSettings` are js_only (SQLite
//! adapter + `process.env`).
//!
//! Env note: the JS module reads `process.env.HEADROOM_URL` once at module
//! load (`DEFAULT_HEADROOM_URL`); the port reads it at call time. Both fall
//! back to `"http://localhost:8787"` on unset/empty — identical unless the
//! env var changes mid-process.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

fn is_js_undefined(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

/// JS `x || {}` for the spread source: only `null`/`undefined` collapse —
/// every other value spreads to its own enumerable props (falsy
/// primitives spread to nothing anyway).
fn spread_source(raw: &Value) -> Vec<(String, Value)> {
    match raw {
        Value::Null => Vec::new(),
        v if is_js_undefined(v) => Vec::new(),
        Value::Object(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        Value::String(s) => s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect(),
        // numbers, booleans: no own enumerable string-keyed props
        _ => Vec::new(),
    }
}

/// `{ ...defaults, ...raw }` preserving JS key order: existing keys keep
/// their position, new keys append in source order.
fn object_spread(defaults: &Map<String, Value>, raw: &Value) -> Map<String, Value> {
    let mut merged = defaults.clone();
    for (k, v) in spread_source(raw) {
        merged.insert(k, v); // IndexMap: insert keeps position on replace, appends on new
    }
    merged
}

/// `DEFAULT_SETTINGS` in source declaration order
/// (`settingsRepo.js:8-77`). `headroomUrl` is env-dependent.
fn default_settings() -> Map<String, Value> {
    let headroom_url = std::env::var("HEADROOM_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "http://localhost:8787".to_string());
    Map::from_iter([
        ("cloudEnabled".to_string(), json!(false)),
        ("tunnelEnabled".to_string(), json!(false)),
        ("tunnelUrl".to_string(), json!("")),
        ("tunnelProvider".to_string(), json!("cloudflare")),
        ("tailscaleEnabled".to_string(), json!(false)),
        ("tailscaleUrl".to_string(), json!("")),
        ("stickyRoundRobinLimit".to_string(), json!(3)),
        ("providerStrategies".to_string(), json!({})),
        ("quotaVisibility".to_string(), json!({})),
        ("comboStrategy".to_string(), json!("fallback")),
        ("comboStickyRoundRobinLimit".to_string(), json!(1)),
        ("comboStrategies".to_string(), json!({})),
        (
            "capacityAdapter".to_string(),
            json!({
                "vision": {"enabled": true, "roundRobin": false, "models": []},
                "pdf": {"enabled": false, "roundRobin": false, "models": []},
                "audioInput": {"enabled": true, "roundRobin": false, "models": []},
                "videoInput": {"enabled": false, "roundRobin": false, "models": []},
            }),
        ),
        ("requireLogin".to_string(), json!(true)),
        ("requireApiKey".to_string(), json!(true)),
        ("tunnelDashboardAccess".to_string(), json!(true)),
        ("authMode".to_string(), json!("password")),
        ("ssoType".to_string(), json!("oidc")),
        ("oidcIssuerUrl".to_string(), json!("")),
        ("oidcClientId".to_string(), json!("")),
        ("oidcClientSecret".to_string(), json!("")),
        ("oidcScopes".to_string(), json!("openid profile email")),
        ("oidcLoginLabel".to_string(), json!("Sign in with OIDC")),
        ("samlEntryPoint".to_string(), json!("")),
        ("samlIssuer".to_string(), json!("urn:9router:sp")),
        ("samlCert".to_string(), json!("")),
        ("samlLoginLabel".to_string(), json!("Sign in with SAML SSO")),
        ("samlAttributeEmail".to_string(), json!("email")),
        ("samlAttributeName".to_string(), json!("name")),
        ("enableObservability".to_string(), json!(false)),
        ("observabilityMaxRecords".to_string(), json!(1000)),
        ("observabilityBatchSize".to_string(), json!(20)),
        ("observabilityFlushIntervalMs".to_string(), json!(5000)),
        ("observabilityMaxJsonSize".to_string(), json!(5)),
        ("outboundProxyEnabled".to_string(), json!(false)),
        ("outboundProxyUrl".to_string(), json!("")),
        ("outboundNoProxy".to_string(), json!("")),
        (
            "mitmRouterBaseUrl".to_string(),
            json!("http://localhost:20128"),
        ),
        ("dnsToolEnabled".to_string(), json!({})),
        ("rtkEnabled".to_string(), json!(true)),
        ("headroomEnabled".to_string(), json!(false)),
        ("headroomUrl".to_string(), json!(headroom_url)),
        ("headroomCompressUserMessages".to_string(), json!(false)),
        ("headroomTimeoutMs".to_string(), json!(3000)),
        ("cavemanEnabled".to_string(), json!(false)),
        ("cavemanLevel".to_string(), json!("full")),
        ("ponytailEnabled".to_string(), json!(false)),
        ("ponytailLevel".to_string(), json!("full")),
        ("customPromptEnabled".to_string(), json!(false)),
        ("customPrompt".to_string(), json!("")),
        ("pxpipeEnabled".to_string(), json!(false)),
        ("pxpipeAutoInstall".to_string(), json!(true)),
        ("pxpipeMinChars".to_string(), json!(25000)),
        ("pxpipeTimeoutMs".to_string(), json!(15000)),
        ("providerOverrides".to_string(), json!({})),
    ])
}

/// JS `typeof v === "string"` for the JSON-representable subset.
fn is_string(v: &Value) -> bool {
    matches!(v, Value::String(_))
}

/// `str.trim()` truthiness: non-empty after trimming JS whitespace.
fn trim_nonempty(s: &str) -> bool {
    !s.trim().is_empty()
}

/// Port of `mergeWithDefaults` (`src/lib/db/repos/settingsRepo.js:79`).
pub fn merge_with_defaults(raw: serde_json::Value) -> Result<serde_json::Value, String> {
    let defaults = default_settings();
    let mut merged = object_spread(&defaults, &raw);

    // Backward-compat pass: any default key left `undefined` (missing or
    // explicitly set to undefined via spread) is restored — except
    // `outboundProxyEnabled`, which infers `true` from a non-empty
    // `outboundProxyUrl` string.
    for (key, def_val) in &defaults {
        let cur = merged.get(key);
        let is_undef = cur.is_none() || cur.is_some_and(is_js_undefined);
        if is_undef {
            if key == "outboundProxyEnabled"
                && merged
                    .get("outboundProxyUrl")
                    .is_some_and(|u| is_string(u) && trim_nonempty(u.as_str().unwrap_or("")))
            {
                merged.insert(key.clone(), json!(true));
            } else {
                merged.insert(key.clone(), def_val.clone());
            }
        }
    }

    // capacityAdapter model rename: `oc/mimo-v2.5-free` →
    // `oc/mimo-v2.6-flash-free`, applied to every entry's `models` array.
    // `merged.capacityAdapter && typeof === "object"` — arrays qualify
    // (Object.keys → indices), null/primitives are skipped.
    let cap = merged.get("capacityAdapter").cloned();
    // `merged.capacityAdapter && typeof === "object"` — the `$undefined`
    // marker stands for JS `undefined` (falsy) and must not qualify.
    if let Some(cap) = cap
        && !is_js_undefined(&cap)
        && (cap.is_object() || cap.is_array())
    {
        // Collect (key → models array) pairs first to satisfy the borrow
        // checker, then write back.
        let mut updates: Vec<(String, Value)> = Vec::new();
        let entries: Vec<(String, Value)> = match &cap {
            Value::Object(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            Value::Array(a) => a
                .iter()
                .enumerate()
                .map(|(i, v)| (i.to_string(), v.clone()))
                .collect(),
            _ => Vec::new(),
        };
        for (key, entry) in entries {
            // `entry?.models` — only plain objects/arrays expose props;
            // primitives yield undefined → Array.isArray fails → skip.
            let models = match &entry {
                Value::Object(m) => m.get("models"),
                Value::Array(_) => None, // arrays have no `models` prop
                _ => None,
            };
            if let Some(Value::Array(models)) = models {
                let renamed: Vec<Value> = models
                    .iter()
                    .map(|m| {
                        if m == &json!("oc/mimo-v2.5-free") {
                            json!("oc/mimo-v2.6-flash-free")
                        } else {
                            m.clone()
                        }
                    })
                    .collect();
                updates.push((key, json!(renamed)));
            }
        }
        if !updates.is_empty() {
            // Write the renamed `models` arrays back into the capacityAdapter
            // value inside `merged`, preserving everything else.
            let mut cap = cap;
            match &mut cap {
                Value::Object(m) => {
                    for (key, models) in updates {
                        if let Some(Value::Object(entry)) = m.get_mut(&key) {
                            entry.insert("models".to_string(), models);
                        }
                    }
                }
                Value::Array(a) => {
                    for (key, models) in updates {
                        if let Ok(i) = key.parse::<usize>()
                            && let Some(Value::Object(entry)) = a.get_mut(i)
                        {
                            entry.insert("models".to_string(), models);
                        }
                    }
                }
                _ => {}
            }
            merged.insert("capacityAdapter".to_string(), cap);
        }
    }

    Ok(Value::Object(merged))
}
