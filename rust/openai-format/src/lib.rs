//! OpenAI message-format filter — `filterToOpenAIFormat`.
//!
//! Real-Rust port of `open-sse/translator/formats/openai.js`, migrated
//! off the rust-anything JS-semantics scaffold. The JS function
//! mutates `body` in place (the `messages`, `tools` and
//! `tool_choice` keys) and returns `body`; the typed API mirrors that
//! exactly: `body` is mutated in place and the function returns
//! `Ok(())`.
//!
//! Behavior (see `src/port.rs`, which graduated to the
//! implementation — it is pure `serde_json`, no N-API):
//! - Early return (no mutation): `body.messages` missing/falsy or not
//!   an array.
//! - Pass 1 normalizes each message: `developer`→`system`; `tool`
//!   role and assistant messages with truthy `tool_calls` pass
//!   through; string `content` passes through; array `content` is
//!   filtered to OpenAI block types (`text`, `image_url`, `image`,
//!   `input_audio`, `audio_url`, `file`, `tool_result`), dropping
//!   `thinking`/`redacted_thinking`/`tool_use`/unknown blocks;
//!   `signature`/`cache_control` are stripped from kept blocks
//!   (`cache_control` re-appended last only when
//!   `opts.preserveCacheControl` is truthy). An all-dropped content
//!   array becomes `[{type:"text",text:""}]`.
//! - Pass 2 drops messages whose content is empty after trim
//!   (string content trimmed; array content kept if any non-text
//!   block or any text block with non-empty trimmed `text`).
//! - `tools` is flattened: `{type:"function",function}` kept;
//!   `{name, input_schema|description}` wrapped into OpenAI function
//!   shape; `functionDeclarations` expanded likewise; empty `tools`
//!   array removes the key.
//! - `tool_choice`: `{type:"auto"}`→`"auto"`, `{type:"any"}`→
//!   `"required"`, `{type:"tool",name}`→`{type:"function",
//!   function:{name}}`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (102 cases);
//! `tests/unit.rs` covers each branch.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`opts` is `Option<&Value>`.** JS `opts = {}` defaults only on
//!   `undefined`; `null` throws a TypeError on
//!   `.preserveCacheControl`. `None` maps to the `{}` default;
//!   `Some(&Value::Null)` reproduces the throw. Other values pass
//!   through verbatim.
//! - **Return is `Result<(), String>`.** JS returns the mutated
//!   `body`; since `body` is already `&mut`, the typed API returns
//!   only the error channel. Error strings keep the JS
//!   `"TypeError: …"` prefix — the N-API adapter and recorded corpus
//!   depend on that shape.
//! - **Wire-marker values** (`$undefined`, `$num`, `$utf16`,
//!   `$bigint`, `$date`, `$map`, `$set`, `$bytes`, `$buffer`) ARE
//!   honored by the port (it implements the JS semantics for them);
//!   the typed API accepts them inside `body`/`opts` `Value`s exactly
//!   like plain JSON.
//! - **`$date` stringification** renders V8's `Date.toString` in UTC
//!   — the host timezone name is not reproducible (documented UNKNOWN,
//!   same as responsesapi-rs).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + optional
//! `js-bridge` re-export) and graduated to the implementation.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API/binary-
//! wire transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/translator/formats/openai.js` keep working
//! during the JS→Rust transition. They are slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is
// deleted.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// Port of `filterToOpenAIFormat` (`openai.js:58`).
///
/// Mutates `body` in place — `messages`, `tools` and `tool_choice`
/// exactly as the JS original (and its N-API adapter's copy-back)
/// do — and returns `Ok(())`. `opts` is `None` for the JS `undefined`
/// default (`{}`); pass `Some(&Value::Null)` to reproduce the JS
/// `null.preserveCacheControl` TypeError.
///
/// Errors are `String`s carrying the JS `"TypeError: …"` message, as
/// recorded by the corpus.
pub fn filter_to_open_ai_format(
    body: &mut Value,
    opts: Option<&Value>,
) -> Result<(), String> {
    // The port works on a clone and returns the full result object;
    // the JS adapter copies the three mutable keys back onto `body`.
    // Reproduce that exactly.
    let body_was_object = matches!(body, Value::Object(_));
    let body_had_messages_array = body
        .get("messages")
        .is_some_and(Value::is_array);
    let opts_v = opts.cloned().unwrap_or_else(|| Value::Object(Default::default()));
    let result = port::filter_to_open_ai_format(body.clone(), opts_v)?;

    // JS adapter copy-back guard: result is a non-array object, body is
    // a non-array object whose ORIGINAL messages was an array.
    if body_was_object
        && body_had_messages_array
        && matches!(&result, Value::Object(_))
    {
        if let (Value::Object(bm), Value::Object(rm)) = (&mut *body, &result) {
            if let Some(m) = rm.get("messages") {
                bm.insert("messages".to_string(), m.clone());
            }
            match rm.get("tools") {
                Some(t) => {
                    bm.insert("tools".to_string(), t.clone());
                }
                None => {
                    bm.shift_remove("tools");
                }
            }
            match rm.get("tool_choice") {
                Some(t) => {
                    bm.insert("tool_choice".to_string(), t.clone());
                }
                None => {
                    bm.shift_remove("tool_choice");
                }
            }
        }
    }
    Ok(())
}
