//! Claude request cloaking helpers (anti-ban tool-name obfuscation).
//!
//! Real-Rust port of the pure slice of 9router
//! `open-sse/utils/claudeCloaking.js`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the preserved original behind
//! the JS wrapper (`js/9router/open-sse/utils/claudeCloaking.js` →
//! `rust/claude-cloaking/index.cjs`).
//!
//! Converted exports (typed API, default build):
//! - [`extract_claude_session_id_from_user_id`] — `userId` → session id.
//! - [`decloak_tool_names`] — restore tool names in a non-streaming
//!   `content` block array.
//! - [`decloak_stream_chunk`] — restore the tool name in one streamed
//!   `content_block_start` SSE chunk.
//!
//! Remaining JS-side exports (documented in
//! `docs/migration/incoming/claude-cloaking.md`):
//! - `cloakClaudeTools` — the producer of [`ToolNameMap`]; deeply entangled
//!   with JS spread/iteration semantics (string/Map/Set/typed-array
//!   `tools`, UTF-16 `$utf16obj` keys). Stays in the `napi-compat` scaffold.
//! - `applyCloaking` and its private helpers — need `crypto`
//!   (randomBytes/randomUUID/sha256) and `getClaudeCliVersion`; never were
//!   part of the Rust port.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (980 cases) through this API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates):
//! - **`Option<Value>` passthrough.** The JS originals return the *same
//!   object reference* when nothing changes; the typed API returns `None`
//!   ("keep the input") instead of a `$passthrough` wire marker.
//! - **Plain JSON only.** Wire markers (`$map`, `$set`, `$utf16`, …) are
//!   treated as ordinary objects; a JS `Set`/`Map` `toolNameMap` is
//!   unrepresentable — [`ToolNameMap`] models the `Map<string, unknown>`
//!   the cloak step produces.
//! - **`{...obj, k: v}` key order.** Integer-index keys are not re-sorted
//!   ahead of string keys (serde `preserve_order` keeps insertion order);
//!   irrelevant for real tool blocks and invisible to `Value` equality.
//! - **Errors.** The scaffold's `TypeError:`-prefixed reasons are bare V8
//!   messages here; the paths reachable from the typed API do not throw
//!   (member reads are non-throwing, matching the port).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` / the JS wrapper keep working
//! during the JS→Rust transition.

use serde_json::{Map, Value};
use std::collections::HashMap;

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;

// ---- constants -----------------------------------------------------------------

/// Suffix appended to client tool names before sending to Claude.
pub const CLAUDE_TOOL_SUFFIX: &str = "_ide";

/// Real Claude Code tool names — a `*_ide` name colliding with one of
/// these is NOT decloaked (it may be a genuine decoy-tool call).
const CC_DEFAULT_TOOLS: &[&str] = &[
    "Task",
    "TaskOutput",
    "TaskStop",
    "TaskCreate",
    "TaskGet",
    "TaskUpdate",
    "TaskList",
    "Bash",
    "Glob",
    "Grep",
    "Read",
    "Edit",
    "Write",
    "NotebookEdit",
    "WebFetch",
    "WebSearch",
    "AskUserQuestion",
    "Skill",
    "EnterPlanMode",
    "ExitPlanMode",
];

/// `toolNameMap` produced by `cloakClaudeTools`: suffixed name → original
/// tool `name` (stored verbatim — JS `Map<string, unknown>`).
pub type ToolNameMap = HashMap<String, Value>;

// ---- JS-semantics helpers for plain JSON ---------------------------------------

/// JS truthiness for plain JSON.
fn json_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj[key]` member read — non-throwing (`null`/primitive → `None`),
/// matching the port's `member_get` used by the decloak paths.
fn member_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?.get(key)
}

/// `{...v, key: val}` on plain JSON — existing keys keep their position
/// (serde `preserve_order`), new keys append; non-object bases spread to
/// an empty object like JS `{...primitive}`.
fn with_member(v: &Value, key: &str, val: Value) -> Value {
    let mut o = match v {
        Value::Object(o) => o.clone(),
        _ => Map::new(),
    };
    o.insert(key.to_string(), val);
    Value::Object(o)
}

/// JS `String.prototype.trim` — WhiteSpace + LineTerminator set
/// (includes U+FEFF, which Rust `char::is_whitespace` lacks).
fn js_trim(s: &str) -> &str {
    fn is_js_ws(c: char) -> bool {
        matches!(
            c,
            '\u{0009}'..='\u{000D}'
                | ' '
                | '\u{00A0}'
                | '\u{1680}'
                | '\u{2000}'..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
        )
    }
    s.trim_matches(is_js_ws)
}

/// `s.replace(/^claude:/i, "")` — ASCII case-insensitive prefix strip.
fn strip_claude_prefix(s: &str) -> &str {
    match s.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("claude:") => &s[7..],
        _ => s,
    }
}

/// Shared tail of the session-id paths: `replace(/^claude:/i, "")
/// .trim() || null`.
fn clean_session_id(s: &str) -> Option<String> {
    let cleaned = js_trim(strip_claude_prefix(s));
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

/// `stripCloakSuffix(name)` (private in JS): `name` minus the `_ide`
/// suffix, unless the *full* name is a real CC tool name or the result
/// would be empty.
fn strip_cloak_suffix(name: &str) -> Option<String> {
    if !name.ends_with(CLAUDE_TOOL_SUFFIX) {
        return None;
    }
    // Faithful to the port: the default-tool check compares the FULL name
    // (no suffixed default-tool name exists, so this never matches today).
    if CC_DEFAULT_TOOLS.contains(&name) {
        return None;
    }
    let stripped = &name[..name.len() - CLAUDE_TOOL_SUFFIX.len()];
    if stripped.is_empty() {
        None
    } else {
        Some(stripped.to_string())
    }
}

// ---- exports ---------------------------------------------------------------------

/// `extractClaudeSessionIdFromUserId(userId)` → session id or `None`.
///
/// - Non-JSON `userId`: strip a leading `claude:` (ASCII case-insensitive)
///   and JS-trim; empty → `None`.
/// - `userId` starting with `{`: `JSON.parse(userId).session_id` must be a
///   non-empty string, then the same strip+trim; parse failure or any
///   other shape → `None`.
///
/// JS `null`/`undefined`/non-string inputs are unrepresentable in `&str`;
/// they all yield `None` in JS as well.
pub fn extract_claude_session_id_from_user_id(user_id: &str) -> Option<String> {
    if user_id.is_empty() {
        return None;
    }
    if user_id.starts_with('{') {
        // `JSON.parse(userId)?.session_id` — parse failure → null.
        let parsed: Value = serde_json::from_str(user_id).ok()?;
        let sid = member_get(&parsed, "session_id")?.as_str()?;
        if sid.is_empty() {
            return None;
        }
        return clean_session_id(sid);
    }
    clean_session_id(user_id)
}

/// `decloakToolNames(body, toolNameMap)` → body with `tool_use` block
/// names restored inside `content`, or `None` for identity passthrough
/// (JS returns the same `body` reference — here the caller keeps it).
///
/// For each `content` block with `type === "tool_use"`: if `block.name`
/// is a key of `tool_name_map` the stored original is written back
/// verbatim; otherwise a trailing `_ide` suffix is stripped (unless the
/// name is a real CC tool name). Non-`tool_use` blocks pass through.
/// `content` not an array → `None`.
pub fn decloak_tool_names(
    body: &Value,
    tool_name_map: Option<&ToolNameMap>,
) -> Option<Value> {
    let content = member_get(body, "content");
    let Value::Array(blocks) = content? else {
        return None;
    };
    let mut out = Vec::with_capacity(blocks.len());
    for block in blocks {
        let is_tool_use = member_get(block, "type").and_then(Value::as_str) == Some("tool_use");
        if !is_tool_use {
            out.push(block.clone());
            continue;
        }
        let bn = member_get(block, "name");
        // `toolNameMap?.has(block.name)` then `.get` — string keys only;
        // non-string names can never hit (map keys are suffixed strings).
        let mapped = bn
            .and_then(Value::as_str)
            .and_then(|name| tool_name_map.and_then(|m| m.get(name)));
        if let Some(orig) = mapped {
            out.push(with_member(block, "name", orig.clone()));
            continue;
        }
        match bn.and_then(Value::as_str).and_then(strip_cloak_suffix) {
            Some(orig) => out.push(with_member(block, "name", Value::String(orig))),
            None => out.push(block.clone()),
        }
    }
    Some(with_member(body, "content", Value::Array(out)))
}

/// `decloakStreamChunk(chunk, toolNameMap)` → chunk with the `tool_use`
/// name inside `content_block` restored, or `None` for identity
/// passthrough.
///
/// Passthrough (`None`) when: `chunk` is falsy or not an object; `type`
/// is not `"content_block_start"`; `content_block.type` is not
/// `"tool_use"`; `content_block.name` is not a string; or neither the map
/// nor the `_ide` fallback yields an original name. Map hits must be
/// *truthy* (`map.get(name) || stripCloakSuffix(name)`); the stored
/// value is then written verbatim.
pub fn decloak_stream_chunk(
    chunk: &Value,
    tool_name_map: Option<&ToolNameMap>,
) -> Option<Value> {
    // `!chunk || typeof chunk !== "object"` → return chunk.
    if !json_truthy(chunk) || !matches!(chunk, Value::Object(_) | Value::Array(_)) {
        return None;
    }
    if member_get(chunk, "type").and_then(Value::as_str) != Some("content_block_start") {
        return None;
    }
    let block = member_get(chunk, "content_block")?;
    if member_get(block, "type").and_then(Value::as_str) != Some("tool_use") {
        return None;
    }
    let bname = member_get(block, "name")?.as_str()?;
    // `toolNameMap?.get(block.name) || stripCloakSuffix(block.name)`.
    let mapped = tool_name_map
        .and_then(|m| m.get(bname))
        .filter(|v| json_truthy(v));
    let original = match mapped {
        Some(m) => m.clone(),
        None => Value::String(strip_cloak_suffix(bname)?),
    };
    let new_block = with_member(block, "name", original);
    Some(with_member(chunk, "content_block", new_block))
}
