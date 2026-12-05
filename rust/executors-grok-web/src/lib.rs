//! Grok web executor pure helpers — `buildGrokVideoPayload`,
//! `findGrokVideoUrl`, `parseOpenAIMessages`.
//!
//! Real-Rust port of the three module-scope helpers staged in
//! `rust/executors-grok-web/oracle.mjs` from
//! `js/9router/open-sse/executors/grok-web.js`. The executor class, its
//! stream/NDJSON readers, TLS/cookie plumbing and `crypto` helpers remain
//! JavaScript (`js_only` in `js/9router/open-sse/executors/grok-web.js`).
//!
//! # Typed API
//!
//! - [`build_grok_video_payload`] takes [`GrokVideoInput`] and returns a
//!   typed [`GrokVideoPayload`]. The `prompt` member is deliberately a
//!   `serde_json::Value`: the JS original inserts it verbatim into the
//!   payload, so arbitrary JSON is a genuine boundary here.
//! - [`find_grok_video_url`] takes `&str` (the NDJSON stream text) and
//!   returns `Option<&str>` into that text — `None` means JS `null`.
//! - [`parse_open_ai_messages`] takes typed [`ChatMessage`] records and
//!   returns a single formatted `String`.
//!
//! # Semantics (source: `oracle.mjs`, recorded in `cases.jsonl`)
//!
//! - Video: `size` is accepted only when `String(size || "")` matches
//!   `^\d{1,2}:\d{1,2}$`, otherwise `16:9`. `duration` must be a positive
//!   finite `Number()` value, otherwise `6`. `message` interpolates the
//!   raw prompt with `--mode=custom` (JS `undefined` when absent).
//! - Video URL: each newline-delimited line is JS-trimmed; a line starting
//!   with `{` is `JSON.parse`d, then nested JSON strings and objects are
//!   visited depth-first in JS `Object.values` order. The first 9 `.mp4`
//!   matches are collected and the last one returned.
//! - Messages: `role` defaults to `"user"`, `developer` maps to `system`;
//!   string `content` is used verbatim, array content joins only `type ==
//!   "text"` parts with a space; blank content is dropped. The last user
//!   message is emitted without a `role:` prefix; entries join with
//!   `\n\n`.
//!
//! # Documented divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - JS `String()`/`Number()` coercions of arbitrary values at the three
//!   function boundaries are unrepresentable in the typed API; the
//!   `napi-compat` bridge keeps the full JS-semantics port.
//! - `find_grok_video_url`'s return borrows from the input text. The
//!   compat bridge clones into an owned JSON value.
//! - Wire-marker objects (`{"$undefined":true}`, `{"$utf16":…}`, …) are
//!   rust-anything transport artifacts; the typed API treats them as
//!   ordinary JSON objects. Marker cases are skipped and counted in
//!   `tests/recorded.rs`.
//! - Lone UTF-16 surrogates cannot appear in `&str`; the compat bridge
//!   retains them through `$utf16` markers.
//!
//! # Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! scaffold, compiled only under the non-default `napi-compat` feature so
//! `index.cjs` and the JS wrappers keep working during migration. The
//! scaffold is slated for deletion — see `Cargo.toml`.

// The real API is `unsafe`-free. The `napi-compat` transition module
// (src/napi.rs) retains the scaffold's `unsafe` buffer access, so the
// crate cannot carry `#![forbid(unsafe_code)]` until that feature is gone.

use serde_json::{Map, Value, json};

const GROK_VIDEO_RESOLUTION: &str = "480p";
const DEFAULT_ASPECT_RATIO: &str = "16:9";
const DEFAULT_DURATION: f64 = 6.0;
const MAX_VIDEO_URL_CANDIDATES: usize = 9;

/// Input to [`build_grok_video_payload`]; models the JS destructuring
/// `{ prompt, size, duration }`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GrokVideoInput {
    /// Verbatim prompt value (JS original interpolates it with
    /// `String(prompt)` in `message` and inserts it raw in
    /// `mediaGenInput.textToVideo.prompt`).
    pub prompt: Option<Value>,
    /// Aspect-ratio candidate, e.g. `"16:9"`; JS `String(size || "")`.
    pub size: Option<Value>,
    /// Duration candidate; JS `Number(duration)` with a positive-finite
    /// guard and `6` fallback.
    pub duration: Option<Value>,
}

impl GrokVideoInput {
    /// Extract the three properties from a plain JS-shaped object.
    /// `None` models JS `undefined` for each member.
    pub fn from_value(value: &Value) -> Self {
        let object = value.as_object();
        Self {
            prompt: object.and_then(|o| o.get("prompt")).cloned(),
            size: object.and_then(|o| o.get("size")).cloned(),
            duration: object.and_then(|o| o.get("duration")).cloned(),
        }
    }
}

/// Typed result of [`build_grok_video_payload`].
#[derive(Debug, Clone, PartialEq)]
pub struct GrokVideoPayload {
    pub prompt: Option<Value>,
    pub message: String,
    pub aspect_ratio: String,
    pub duration: f64,
}

impl GrokVideoPayload {
    /// The JS-shaped request body, with the exact key insertion order of
    /// `oracle.mjs`.
    pub fn to_value(&self) -> Value {
        let mut text_to_video = Map::new();
        text_to_video.insert("prompt".into(), self.prompt.clone().unwrap_or_else(undefined));
        text_to_video.insert("aspectRatio".into(), json!(self.aspect_ratio));
        text_to_video.insert("duration".into(), js_number(self.duration));
        text_to_video.insert("resolutionName".into(), json!(GROK_VIDEO_RESOLUTION));

        let mut media_gen_input = Map::new();
        media_gen_input.insert("textToVideo".into(), Value::Object(text_to_video));

        let mut response_metadata = Map::new();
        response_metadata.insert("experiments".into(), json!([]));
        response_metadata.insert(
            "modelConfigOverride".into(),
            json!({"modelMap": {}}),
        );

        let mut out = Map::new();
        out.insert("modelName".into(), json!("imagine-video-gen"));
        out.insert("message".into(), json!(self.message));
        out.insert("enableImageStreaming".into(), json!(true));
        out.insert("enableSideBySide".into(), json!(true));
        out.insert("sendFinalMetadata".into(), json!(true));
        out.insert("responseMetadata".into(), Value::Object(response_metadata));
        out.insert("mediaGenInput".into(), Value::Object(media_gen_input));
        out.insert("kind".into(), json!("CONVERSATION_KIND_IMAGINE"));
        Value::Object(out)
    }
}

/// One chat message accepted by [`parse_open_ai_messages`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatMessage {
    pub role: Option<String>,
    pub content: Option<MessageContent>,
}

/// `msg.content`: a string or an array of `{ type, text }` parts.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageContent {
    Text(String),
    Parts(Vec<MessagePart>),
}

/// One array-content part. Only `type == "text"` parts contribute.
#[derive(Debug, Clone, PartialEq)]
pub struct MessagePart {
    pub part_type: Option<String>,
    pub text: Option<String>,
}

/// JS `String(v)` for the raw values the typed inputs carry.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JS `Number(v)`; only finite results matter for the duration guard.
fn js_number_value(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_string_to_number(s),
        // Number(array) = Number(array.join(",")); nested arrays recurse.
        Value::Array(items) => js_string_to_number(
            &items
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    Value::String(s) => s.clone(),
                    other => js_string(other),
                })
                .collect::<Vec<_>>()
                .join(","),
        ),
        Value::Object(_) => f64::NAN,
    }
}

/// JS `Number(string)` with radix-literal handling; V8's exact grammar is
/// kept in `napi-compat` for arbitrary inputs.
fn js_string_to_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    let radix_parsed = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i128::from_str_radix(h, 16).ok().map(|v| v as f64)
    } else if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        i128::from_str_radix(b, 2).ok().map(|v| v as f64)
    } else if let Some(o) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        i128::from_str_radix(o, 8).ok().map(|v| v as f64)
    } else {
        None
    };
    if let Some(v) = radix_parsed {
        return v;
    }
    let (neg, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    match rest.parse::<f64>() {
        Ok(v) => {
            if neg {
                -v
            } else {
                v
            }
        }
        Err(_) => f64::NAN,
    }
}

/// JS number as `serde_json::Value` with V8 integer rendering.
fn js_number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

fn undefined() -> Value {
    json!({"$undefined": true})
}

/// Whether `s` is a canonical `^\d{1,2}:\d{1,2}$` aspect ratio.
fn is_aspect_ratio(s: &str) -> bool {
    let mut parts = s.split(':');
    let valid_part = |p: Option<&str>| {
        p.is_some_and(|p| !p.is_empty() && p.len() <= 2 && p.bytes().all(|b| b.is_ascii_digit()))
    };
    valid_part(parts.next()) && valid_part(parts.next()) && parts.next().is_none()
}

/// Whether `s` contains `.mp4` followed by `?`, `#` or end (case-insensitive).
fn is_mp4_url(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower
        .match_indices(".mp4")
        .any(|(i, _)| matches!(lower.as_bytes().get(i + 4), None | Some(b'?') | Some(b'#')))
}

/// JS `String.prototype.trim` — WhiteSpace + LineTerminator + U+FEFF.
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// Build the Grok Imagine video request body.
pub fn build_grok_video_payload(input: &GrokVideoInput) -> GrokVideoPayload {
    let size_text = input
        .size
        .as_ref()
        .filter(|v| js_truthy(v))
        .map(js_string)
        .unwrap_or_default();
    let aspect_ratio = if is_aspect_ratio(&size_text) {
        input.size.as_ref().map(js_string).unwrap_or_default()
    } else {
        DEFAULT_ASPECT_RATIO.to_string()
    };

    let duration = input
        .duration
        .as_ref()
        .map(js_number_value)
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(DEFAULT_DURATION);

    let message = format!(
        "{} --mode=custom",
        input.prompt.as_ref().map(js_string).unwrap_or_else(|| "undefined".into())
    );
    GrokVideoPayload {
        prompt: input.prompt.clone(),
        message,
        aspect_ratio,
        duration,
    }
}

/// Plain-JSON JS truthiness.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Depth-first walk of the parsed NDJSON value; collects up to 9 mp4 URLs.
fn visit_video_url(value: &Value, found: &mut Vec<String>) {
    if found.len() > MAX_VIDEO_URL_CANDIDATES {
        return;
    }
    match value {
        Value::String(s) => {
            if is_mp4_url(s) {
                found.push(s.clone());
                return;
            }
            let trimmed = js_trim(s);
            if trimmed.starts_with('{') || trimmed.starts_with('[') {
                if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
                    visit_video_url(&parsed, found);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                visit_video_url(item, found);
            }
        }
        Value::Object(o) => {
            // Object.values: canonical integer keys ascending, then the
            // remaining keys in insertion order (serde_json preserve_order).
            let mut indexed: Vec<(u64, &Value)> = Vec::new();
            let mut rest: Vec<&Value> = Vec::new();
            for (key, val) in o {
                if let Some(index) = canonical_array_index(key) {
                    indexed.push((index, val));
                } else {
                    rest.push(val);
                }
            }
            indexed.sort_by_key(|(index, _)| *index);
            for val in indexed
                .into_iter()
                .map(|(_, val)| val)
                .chain(rest)
            {
                visit_video_url(val, found);
            }
        }
        _ => {}
    }
}

fn canonical_array_index(key: &str) -> Option<u64> {
    if key.is_empty()
        || key.len() > 10
        || !key.bytes().all(|b| b.is_ascii_digit())
        || (key.len() > 1 && key.starts_with('0'))
    {
        return None;
    }
    key.parse().ok()
}

/// Find the last `.mp4` URL in the Grok NDJSON stream.
///
/// `None` is the JS `null` returned when no candidate exists. The result
/// borrows from `text` because every candidate comes from that text or a
/// JSON string nested inside it.
pub fn find_grok_video_url(text: &str) -> Option<&str> {
    let mut found: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let trimmed = js_trim(line);
        if !trimmed.starts_with('{') {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
            visit_video_url(&parsed, &mut found);
        }
    }
    found.last().map(String::as_str)
}

/// Render parsed chat messages in the compact Grok prompt format.
pub fn parse_open_ai_messages(messages: &[ChatMessage]) -> String {
    let mut extracted: Vec<(String, String)> = Vec::new();
    for msg in messages {
        let role = match msg.role.as_deref() {
            Some("developer") => "system",
            Some(role) if !role.is_empty() => role,
            _ => "user",
        };
        let content = match &msg.content {
            Some(MessageContent::Text(text)) => text.clone(),
            Some(MessageContent::Parts(parts)) => parts
                .iter()
                .filter(|p| p.part_type.as_deref() == Some("text"))
                .map(|p| p.text.as_deref().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(" "),
            None => String::new(),
        };
        if js_trim(&content).is_empty() {
            continue;
        }
        extracted.push((role.to_string(), content));
    }

    let last_user_idx = extracted
        .iter()
        .rposition(|(role, _)| role == "user")
        .map(|i| i as i64)
        .unwrap_or(-1);

    extracted
        .iter()
        .enumerate()
        .map(|(i, (role, text))| {
            if i as i64 == last_user_idx {
                text.clone()
            } else {
                format!("{role}: {text}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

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
