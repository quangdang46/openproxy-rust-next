//! Xiaomi MiMo account-service base-URL resolution.
//!
//! Real-Rust port of the pure export of 9router
//! `open-sse/shared/mimoAccount.js` (`resolveMimoServerBase`, `:147`),
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: `js/9router/open-sse/shared/mimoAccount.js` (which delegates
//! to this crate's `napi-compat` bridge).
//!
//! Semantics: `String(providerSpecificData?.region || "").toLowerCase()`
//! looked up in `API_BASE_BY_REGION` (`:35-41`), falling back to the SGP
//! (international) cluster — 1:1 with MiMo Desktop's
//! `API_BASE_BY_REGION`/`DEFAULT_API_BASE`.
//!
//! Every other export in the module (`acquireServiceCookie`,
//! `resolveMimoSession`, the pass-Jar/cache helpers, …) is
//! fs/network/cache bound and stays JS-only (`js_only` in
//! `rust-anything.json`).
//!
//! API boundary: [`resolve_mimo_server_base`] takes the
//! `providerSpecificData` object as `Option<&serde_json::Value>` — the
//! domain genuinely is "a JSON blob that may carry a `region` key".
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (25 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`providerSpecificData` must be a JSON object (or `None`).**
//!   Non-object JS inputs (`"x"`, `[]`, `5`) have no `.region` → SGP;
//!   callers should pass `None` for those. `{"$undefined":true}` markers
//!   and lone-surrogate strings are unrepresentable in plain `Value`.
//! - **`region` `ToString`/`toLowerCase` on plain JSON.** Arrays join
//!   with `,` (so `["cn"]` → `"cn"`), objects → `"[object Object]"`,
//!   numbers → JS number formatting — reproduced for the JSON subset.
//!   Unicode `toLowerCase` uses Rust's `str::to_lowercase` (full Unicode,
//!   a superset of what the ASCII region keys need).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/mimoAccount.js` keep working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::Value;

/// `API_BASE_BY_REGION` (`mimoAccount.js:35-41`).
const API_BASE_CN: &str = "https://mimo-server-cn.xiaomimimo.com";
const API_BASE_SGP: &str = "https://mimo-server-sgp.xiaomimimo.com";
const API_BASE_AMS: &str = "https://mimo-server-ams.xiaomimimo.com";
const API_BASE_RU: &str = "https://mimo-server-ru.xiaomimimo.com";
const API_BASE_IN: &str = "https://mimo-server-in.xiaomimimo.com";

/// JS truthiness for plain `serde_json::Value`.
fn js_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().is_none_or(|f| f == 0.0 || f.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Array(_) | Value::Object(_) => false,
    }
}

/// JS `ToString` for the JSON-representable subset: primitives verbatim,
/// arrays comma-join (nullish elements → `""`), objects →
/// `"[object Object]"`.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                // Array#join: null/undefined elements → ""; everything
                // else ToString'd (0/false/"" still produce "0"/"false"/"").
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// Port of `resolveMimoServerBase` (`open-sse/shared/mimoAccount.js:147`).
///
/// `provider_specific_data` is the account's `providerSpecificData` JSON
/// blob; `None` (or any non-object / missing / falsy `region`) resolves
/// to the SGP default, matching `providerSpecificData?.region || ""`.
pub fn resolve_mimo_server_base(provider_specific_data: Option<&Value>) -> &'static str {
    // `providerSpecificData?.region` — `?.` on null/undefined yields
    // undefined; on primitives/arrays `.region` is undefined too.
    let region = provider_specific_data
        .and_then(|d| d.get("region"))
        .filter(|v| !js_falsy(v));
    let key = region.map(js_to_string).unwrap_or_default().to_lowercase();
    match key.as_str() {
        "cn" => API_BASE_CN,
        "ams" => API_BASE_AMS,
        "ru" => API_BASE_RU,
        "in" => API_BASE_IN,
        // "sgp" and every unknown/empty region fall back to the default.
        _ => API_BASE_SGP,
    }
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
