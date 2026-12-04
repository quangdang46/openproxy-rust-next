//! Typed API for `open-sse/executors/chatgpt-web/attachments.js` —
//! ChatGPT Web attachment content-part detection and source extraction.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally AND `pub`: it is
//!   the verified pure-Rust engine (no napi dependencies) and is also
//!   consumed as an rlib by `chatgpt-web-adapter`
//!   (`default-features = false`) — see
//!   `docs/migration/real-crate-migration.md` §6a / the `web-tools`
//!   precedent.
//! - `js`/`utf16`/`wire` are the wire-marker/UTF-16 helpers `port`
//!   needs (`wire` is pure Rust and stays unconditional, matching the
//!   scaffold layout this crate shipped with).
//! - `napi_api` exists only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md
//!   directive 4).
//!
//! # JS semantics preserved by `port`
//!
//! The original operates on raw JS values: `isChatGptWebAttachment
//! ContentPart` accepts a `data:image/...` string OR an object whose
//! `type` is one of `file`/`image`/`image_url`/`input_file`/
//! `input_image` (lower-cased, any JS type coerced); non-objects are
//! `false`. `extractChatGptWebAttachmentSources` requires `messages`
//! to be a real JS Array — any other truthy value raises the recorded
//! TypeError — then walks content parts collecting image/file sources
//! with a 10-attachment cap (`ChatGptWebAttachmentError`). The typed
//! API below takes Rust types for the supported path; the full
//! JS-value semantics remain in [`port`].

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
pub mod wire;

#[cfg(feature = "napi-compat")]
mod napi_api;

/// Attachment `type` values accepted by
/// `isChatGptWebAttachmentContentPart` (compared lower-cased).
pub const ATTACHMENT_PART_TYPES: &[&str] =
    &["file", "image", "image_url", "input_file", "input_image"];

/// `isChatGptWebAttachmentContentPart` — `true` when `part` is a
/// `data:image/...` string or an object whose `type` (case-insensitive)
/// is one of [`ATTACHMENT_PART_TYPES`]. Non-object/non-string values
/// are `false`.
///
/// Takes the wire-`Value` form because a content part is a JSON
/// fragment of a chat message — the JS original's `typeof`/property
/// coercion is preserved exactly by [`port`].
pub fn is_attachment_content_part(part: &Value) -> bool {
    port::is_chat_gpt_web_attachment_content_part(part.clone())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// `extractChatGptWebAttachmentSources` over a typed message slice:
/// collects image/file attachment sources in document order, capped
/// at 10 (`ChatGptWebAttachmentError` on overflow — surfaced as the
/// `Err` string, same text as JS).
///
/// The JS original throws a TypeError when `messages` is not a real
/// Array; a Rust `&[Value]` is always a real array, so that failure
/// mode does not exist here — callers holding an untyped JS value
/// should use [`port::extract_chat_gpt_web_attachment_sources`]
/// directly.
pub fn extract_attachment_sources(messages: &[Value]) -> Result<Vec<Value>, String> {
    let out = port::extract_chat_gpt_web_attachment_sources(Value::Array(messages.to_vec()))?;
    match out {
        Value::Array(items) => Ok(items),
        _ => Err("ChatGptWebAttachmentError: unexpected extract result".to_string()),
    }
}
