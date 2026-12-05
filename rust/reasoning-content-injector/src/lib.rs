//! Reasoning-content placeholder injection — real Rust API for 9router
//! `open-sse/utils/reasoningContentInjector.js` (`injectReasoningContent`).
//!
//! Some thinking-mode providers require non-empty `reasoning_content` on
//! assistant messages; OpenAI-format clients omit it, so the injector copies
//! each eligible message with `reasoning_content: " "` (never mutating input).
//! The source of truth is `js/9router/open-sse/utils/reasoningContentInjector.js`
//! plus `docs/behavioral-spec/04-core-engine/reasoning-content-injector.md`.
//!
//! # API
//!
//! [`inject_reasoning_content`] takes [`InjectInput`] (typed provider/model,
//! body kept as `serde_json::Value` — a genuine arbitrary-JSON boundary) and
//! returns [`InjectionResult`] with the transformed body. The rule is exposed
//! via [`InjectInput::rule()`] (provider rules win over model rules) and the
//! DeepSeek V4 alias via [`InjectInput::deepseek_alias()`]; both are computed
//! on the same inputs as the original function and applied in the same order
//! (alias first, then message injection). Duplicate-free and idempotent on
//! message objects: those with an existing non-empty string
//! `reasoning_content` are left untouched.
//!
//! # Intentional divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, `{"$utf16":…}`,
//!   `{"$bytes":…}`, `{"$map":…}`, `{"$set":…}`, `{"$date":…}`) are
//!   rust-anything transport encodings, not real API payloads. The typed API
//!   treats them as ordinary JSON objects; recorded cases containing them are
//!   skipped and counted in `tests/recorded.rs`. The JS wrapper's
//!   `napi-compat` path still understands them.
//! - **JS coercions** (`ToPropertyKey`/`String()` on numbers, booleans,
//!   arrays and objects for provider/model lookups and regex matches) are not
//!   reproduced: provider and model keys must be strings in the typed API.
//!   Case-insensitive matching of `/^kimi-/i` and `/deepseek/i` on strings is
//!   preserved with ECMAScript single-char `Canonicalize`.
//! - **Non-object inputs** (primitives/arrays as the argument, and destructure
//!   `null`/`undefined` TypeErrors) are unrepresentable in [`InjectInput`];
//!   they stay in the `napi-compat` scaffold and the recorded test skips them.
//! - **Truthy non-array `messages`** throws an error carrying the bare V8
//!   message (`TypeError: body.messages.map is not a function`) — plain JSON
//!   objects/strings/numbers reach it; wire-marker byte arrays (`Uint8Array`,
//!   which has `.map`) are unrepresentable and skipped.
//! - Only string assistant `reasoning_content` counts as existing; a
//!   wire-encoded string (`{"$utf16":[…]}`) is an ordinary object here and is
//!   overwritten with the placeholder.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` and the JS wrapper keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the feature
//! comment in `Cargo.toml`. Until then this crate cannot carry
//! `#![forbid(unsafe_code)]` (the wire uses `unsafe` buffer access).

use serde_json::{Map, Value};

/// The injected placeholder (one space — non-empty, so upstream validation
/// accepts it while the model sees no meaningful reasoning text).
pub const PLACEHOLDER: &str = " ";
/// The canonical model id written by the DeepSeek V4 pro alias.
pub const DEEPSEEK_V4_PRO: &str = "deepseek-v4-pro";

/// Which assistant messages receive the placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionRule {
    /// Only assistant messages carrying a non-empty `tool_calls` array.
    ToolCalls,
    /// Every assistant message without existing reasoning.
    All,
}

/// Registered provider rules: only these four registry entries define
/// `reasoningInject`, all with `{ scope: "all" }`.
const PROVIDER_RULES: &[&str] = &["deepseek", "minimax", "minimax-cn", "opencode"];

/// `provider` / `model` / request body from `injectReasoningContent({…})`.
/// `None` provider/model models JS `undefined` (absent member).
#[derive(Debug, Clone, PartialEq)]
pub struct InjectInput {
    pub provider: Option<String>,
    pub model: Option<String>,
    pub body: Value,
}

impl InjectInput {
    /// Build from an arbitrary JSON argument, preserving plain-JSON string
    /// members. Returns `None` for the JS destructure TypeErrors (`null`,
    /// `undefined`) and for non-object arguments, which are outside the typed
    /// domain (the `napi-compat` scaffold still handles them).
    pub fn from_value(v: &Value) -> Option<Self> {
        let obj = v.as_object()?;
        let string = |key: &str| obj.get(key).and_then(Value::as_str).map(str::to_owned);
        Some(Self {
            provider: string("provider"),
            model: string("model"),
            body: obj.get("body").cloned().unwrap_or(Value::Null),
        })
    }

    /// `providerRule || modelRule` — provider rules always win.
    pub fn rule(&self) -> Option<InjectionRule> {
        if self
            .provider
            .as_deref()
            .is_some_and(|p| PROVIDER_RULES.contains(&p))
        {
            return Some(InjectionRule::All);
        }
        let Some(model) = &self.model else {
            return None;
        };
        if ci_starts_with(model, "kimi-") {
            Some(InjectionRule::ToolCalls)
        } else if ci_contains(model, "deepseek") {
            Some(InjectionRule::All)
        } else {
            None
        }
    }

    /// `applyDeepSeekV4ProAlias` — runs for every call, before injection,
    /// only when the provider is exactly `"deepseek"` and one of the two V4
    /// pro aliases matches the model.
    pub fn deepseek_alias(&self) -> Option<DeepSeekAlias> {
        if self.provider.as_deref() != Some("deepseek") {
            return None;
        }
        match self.model.as_deref()? {
            "deepseek-v4-pro-max" => Some(DeepSeekAlias::Max),
            "deepseek-v4-pro-none" => Some(DeepSeekAlias::None),
            _ => None,
        }
    }
}

/// The two DeepSeek V4 pro model aliases (both rewrite `model` to
/// `deepseek-v4-pro` and set `extra_body.thinking.type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeepSeekAlias {
    /// `thinking.type: "enabled"`, `reasoning_effort: "max"`.
    Max,
    /// `thinking.type: "disabled"`, `reasoning_effort` removed.
    None,
}

/// Result of the transform; `body` is the JS-shaped object to send upstream.
#[derive(Debug, Clone, PartialEq)]
pub struct InjectionResult {
    pub body: Value,
}

impl InjectionResult {
    /// The transformed body. Kept as a method so callers can pass the result
    /// around without committing to JSON serialization.
    pub fn into_body(self) -> Value {
        self.body
    }
}

/// ECMAScript `Canonicalize` for case-insensitive regex matching: the single
/// char of `toUppercase()` when it has exactly one, else the char itself.
fn canon(c: char) -> char {
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

fn ci_starts_with(text: &str, prefix: &str) -> bool {
    let text: Vec<char> = text.chars().map(canon).collect();
    let prefix: Vec<char> = prefix.chars().map(canon).collect();
    text.len() >= prefix.len() && text[..prefix.len()] == prefix[..]
}

fn ci_contains(text: &str, needle: &str) -> bool {
    let text: Vec<char> = text.chars().map(canon).collect();
    let needle: Vec<char> = needle.chars().map(canon).collect();
    if needle.is_empty() {
        return true;
    }
    text.windows(needle.len()).any(|w| w == needle)
}

/// JS truthiness on plain JSON.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Own-enumerable spread of plain JSON: objects copy entries, arrays spread to
/// index keys, other types contribute nothing. Wire markers are ordinary
/// objects in the typed domain, so `{"$bytes":[…]}` stays an object (documented
/// divergence).
fn spread_object(v: &Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m.clone(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        _ => Map::new(),
    }
}

/// `{ ...m, reasoning_content: " " }` for a plain object message.
fn inject_message(m: &Value) -> Value {
    let mut out = spread_object(m);
    out.insert("reasoning_content".into(), Value::from(PLACEHOLDER));
    Value::Object(out)
}

/// `m?.role === "assistant"` — strict string equality on plain JSON.
fn is_assistant(m: &Value) -> bool {
    m.as_object()
        .and_then(|o| o.get("role"))
        .and_then(Value::as_str)
        == Some("assistant")
}

/// `typeof rc === "string" && rc.length > 0` on plain JSON (JS length counts
/// UTF-16 units; a non-empty Rust string always has at least one unit).
fn has_reasoning(m: &Value) -> bool {
    m.as_object()
        .and_then(|o| o.get("reasoning_content"))
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty())
}

fn should_inject(m: &Value, rule: InjectionRule) -> bool {
    if !is_assistant(m) || has_reasoning(m) {
        return false;
    }
    match rule {
        InjectionRule::All => true,
        InjectionRule::ToolCalls => m
            .as_object()
            .and_then(|o| o.get("tool_calls"))
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty()),
    }
}

/// The alias part of the JS function: rebuild `extra_body`/`thinking` with
/// spread semantics and write the canonical model / effort fields.
fn apply_alias(alias: DeepSeekAlias, body: &Value) -> Value {
    if !truthy(body) {
        return body.clone();
    }
    let (thinking_type, effort) = match alias {
        DeepSeekAlias::Max => ("enabled", Some("max")),
        DeepSeekAlias::None => ("disabled", None),
    };

    let empty = Value::Object(Map::new());
    let extra_body_raw = body
        .as_object()
        .and_then(|o| o.get("extra_body"))
        .filter(|v| truthy(v))
        .unwrap_or(&empty);
    let thinking_raw = extra_body_raw
        .as_object()
        .and_then(|o| o.get("thinking"))
        .filter(|v| truthy(v))
        .unwrap_or(&empty);

    let mut thinking = spread_object(thinking_raw);
    thinking.insert("type".into(), Value::from(thinking_type));
    let mut extra_body = spread_object(extra_body_raw);
    extra_body.insert("thinking".into(), Value::Object(thinking));

    let mut next = spread_object(body);
    next.insert("model".into(), Value::from(DEEPSEEK_V4_PRO));
    next.insert("extra_body".into(), Value::Object(extra_body));
    match effort {
        Some(e) => {
            next.insert("reasoning_effort".into(), Value::from(e));
        }
        None => {
            next.shift_remove("reasoning_effort");
        }
    }
    Value::Object(next)
}

/// Port of `injectReasoningContent` over the typed domain.
///
/// `Err` carries the bare V8 message when `body.messages` is truthy but has
/// no `.map` (JS throws a `TypeError`).
pub fn inject_reasoning_content(input: &InjectInput) -> Result<InjectionResult, String> {
    let alias_body = match input.deepseek_alias() {
        Some(alias) => apply_alias(alias, &input.body),
        None => input.body.clone(),
    };

    let Some(rule) = input.rule() else {
        return Ok(InjectionResult { body: alias_body });
    };
    let messages = alias_body
        .as_object()
        .and_then(|o| o.get("messages"))
        .filter(|v| truthy(v));
    let Some(messages) = messages else {
        return Ok(InjectionResult { body: alias_body });
    };
    let Some(items) = messages.as_array() else {
        return Err("TypeError: body.messages.map is not a function".into());
    };
    let mapped = Value::Array(
        items
            .iter()
            .map(|m| {
                if should_inject(m, rule) {
                    inject_message(m)
                } else {
                    m.clone()
                }
            })
            .collect(),
    );

    let mut out = spread_object(&alias_body);
    out.insert("messages".into(), mapped);
    Ok(InjectionResult {
        body: Value::Object(out),
    })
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
