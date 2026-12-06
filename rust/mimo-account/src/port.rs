//! The Rust port of `open-sse/shared/mimoAccount.js`.
//!
//! `resolveMimoServerBase` is the only portable export: it maps a
//! `providerSpecificData.region` hint onto the Xiaomi account-service cluster
//! host (1:1 with MiMo Desktop's `API_BASE_BY_REGION`/`DEFAULT_API_BASE`).
//! Everything else in the module is fs/network/cache bound and stays JS
//! (`js_only` in `rust-anything.json`).

#![forbid(unsafe_code)]

use serde_json::Value;

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else {
                "object"
            }
        }
    }
}

fn js_falsy(v: &Value) -> bool {
    match js_typeof(v) {
        "undefined" => true,
        "object" => v.is_null(),
        "boolean" => !v.as_bool().unwrap_or(false),
        "number" => {
            let n = js_bridge::js::as_number(v).unwrap_or(f64::NAN);
            n == 0.0 || n.is_nan()
        }
        "string" => js_bridge::js::string_units(v)
            .map(|u| u.is_empty())
            .unwrap_or_else(|| v.as_str().map(|s| s.is_empty()).unwrap_or(false)),
        _ => false,
    }
}

/// `String(v)` for the JSON-representable subset (objects -> "[object Object]",
/// arrays -> comma-join, null -> "null").
fn js_to_string(v: &Value) -> String {
    match js_typeof(v) {
        "undefined" => "undefined".to_string(),
        "object" => {
            if v.is_null() {
                "null".to_string()
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if let Some(items) = v.as_array() {
                items
                    .iter()
                    .map(|x| {
                        if js_typeof(x) == "undefined" || matches!(x, Value::Null) {
                            String::new()
                        } else {
                            js_to_string(x)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                "[object Object]".to_string()
            }
        }
        "boolean" => v.as_bool().unwrap_or(false).to_string(),
        "number" => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "string" => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Port of `resolveMimoServerBase` (`open-sse/shared/mimoAccount.js:141`).
///
/// `String(providerSpecificData?.region || "").toLowerCase()` looked up in
/// `API_BASE_BY_REGION`, falling back to the SGP (international) cluster.
pub fn resolve_mimo_server_base(
    provider_specific_data: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    // `providerSpecificData?.region` — `?.` on null/undefined yields undefined;
    // on primitives/arrays `.region` is undefined too.
    let region = provider_specific_data
        .as_ref()
        .and_then(|d| d.get("region"))
        .filter(|v| !js_falsy(v));
    let region_string = region.map(js_to_string).unwrap_or_default();
    // JS `toLowerCase` — ASCII-equivalent for every region key in the table.
    let key = region_string.to_lowercase();
    let base = match key.as_str() {
        "cn" => "https://mimo-server-cn.xiaomimimo.com",
        "ams" => "https://mimo-server-ams.xiaomimimo.com",
        "ru" => "https://mimo-server-ru.xiaomimimo.com",
        "in" => "https://mimo-server-in.xiaomimimo.com",
        // "sgp" and every unknown/empty region fall back to the default.
        _ => "https://mimo-server-sgp.xiaomimimo.com",
    };
    Ok(Value::String(base.to_string()))
}
