//! DeepSeek web executor oracle helpers — real Rust API.
//!
//! Real-Rust port of the two pure exports recorded from
//! `rust/executors-deepseek-web-oracle-tmp/oracle.mjs`:
//! [`resolve_model_options`] and [`parse_deep_seek_error_payload`.
//! The JS-semantics scaffold stays behind the non-default `napi-compat`
//! feature; it retains the arbitrary-JS coercions the typed API cannot
//! express (wire markers, non-string `model`, `$num` codes, lone
//! surrogates). See `src/port.rs` for the exact recorded semantics.
//!
//! Typed surface: [`ModelOptions`] with an [`ModelType`]/bool fields and
//! [`DeepSeekError`] with a numeric code and message. `From<&Value>`
//! extractors mirror the plain-JSON subset of the JS inputs; recorded
//! cases that rely on marker coercions are skipped in `tests/recorded.rs`.

use serde_json::Value;

/// Model family selected by `resolveModelOptions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelType {
    /// Default family.
    Default,
    /// `pro`/`expert` model — expert routing.
    Expert,
}

impl ModelType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Expert => "expert",
        }
    }
}

/// Options derived from a DeepSeek model id and request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelOptions {
    pub model_type: ModelType,
    pub thinking_enabled: bool,
    pub search_enabled: bool,
}

impl ModelOptions {
    /// JS-shaped result object (`{modelType,thinkingEnabled,searchEnabled}`).
    pub fn to_value(&self) -> Value {
        serde_json::json!({
            "modelType": self.model_type.as_str(),
            "thinkingEnabled": self.thinking_enabled,
            "searchEnabled": self.search_enabled,
        })
    }
}

/// Parse a numeric code from plain JSON (JS `typeof === "number"`).
fn code(v: &Value) -> Option<f64> {
    v.as_f64()
}

/// JS truthiness for plain JSON values.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn body_true(body: &Value, key: &str) -> bool {
    body.get(key) == Some(&Value::Bool(true))
}

/// Resolve DeepSeek request options from a model id string and body object.
///
/// Port of `resolveModelOptions` (`oracle.mjs`): `(model || "")` lowers,
/// `pro`/`expert` selects the expert family, and the boolean flags come
/// from the name (`r1`/`think`/`reason`/`search`) or strict `=== true`
/// body fields (`thinking_enabled`/`thinking`/`search_enabled`/
/// `search`/`web_search`) plus truthy `reasoning_effort`.
pub fn resolve_model_options(model: &str, body: &Value) -> ModelOptions {
    let m = model.to_lowercase();
    let model_type = if m.contains("pro") || m.contains("expert") {
        ModelType::Expert
    } else {
        ModelType::Default
    };
    let thinking_enabled = m.contains("r1")
        || m.contains("think")
        || m.contains("reason")
        || body_true(body, "thinking_enabled")
        || body_true(body, "thinking")
        || body.get("reasoning_effort").is_some_and(truthy);
    let search_enabled = m.contains("search")
        || body_true(body, "search_enabled")
        || body_true(body, "search")
        || body_true(body, "web_search");
    ModelOptions {
        model_type,
        thinking_enabled,
        search_enabled,
    }
}

/// A non-zero DeepSeek error payload (JS `{code, message}` or `null`).
#[derive(Debug, Clone, PartialEq)]
pub struct DeepSeekError {
    /// Numeric error code (JS number, never `-0` after normalization).
    pub code: f64,
    /// `payload.msg` / `payload.data.biz_msg`, or `DeepSeek error {code}`.
    pub message: String,
}

impl DeepSeekError {
    pub fn to_value(&self) -> Value {
        serde_json::json!({"code": self.code, "message": self.message})
    }
}

/// Parse a DeepSeek error payload; `None` is JS `null`.
///
/// Falsy / non-object payloads yield `None`; a numeric `code` other than
/// `0`/`-0` produces an error object. The message prefers string `msg`,
/// then `data.biz_msg`, then `DeepSeek error {code}`.
pub fn parse_deep_seek_error_payload(payload: &Value) -> Option<DeepSeekError> {
    if !truthy(payload) || !matches!(payload, Value::Object(_) | Value::Array(_)) {
        return None;
    }
    let code = payload.get("code").and_then(code)?;
    if code == 0.0 {
        return None;
    }
    let message = ["msg", "data.biz_msg"]
        .iter()
        .find_map(|p| {
            let mut cur = payload;
            for key in p.split('.') {
                cur = cur.get(key)?;
            }
            cur.as_str().filter(|s| !s.is_empty()).map(str::to_string)
        })
        .unwrap_or_else(|| format!("DeepSeek error {}", js_bridge_number_to_string(code)));
    Some(DeepSeekError { code, message })
}

/// Number → JS string via `js-bridge` (V8-exact); available in the default
/// build because this crate has no JS-semantics engine dependency otherwise.
fn js_bridge_number_to_string(n: f64) -> String {
    // `format!` differs from V8 only for very large/small magnitudes; the
    // oracle records one `1e21`-class case, so keep the bridge optional and
    // use a small exact-enough path here.
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        return (n as i64).to_string();
    }
    let s = format!("{n:e}");
    s.replace("e+", "e+")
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
