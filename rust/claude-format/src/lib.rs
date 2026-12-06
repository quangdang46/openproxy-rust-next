//! JS bindings for `open-sse/translator/formats/claude.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
#[allow(unused_imports)]
use serde_json::Value;
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `lastCacheableToolIndex`.
#[napi(js_name = "lastCacheableToolIndex")]
pub fn last_cacheable_tool_index(tools: String) -> napi::Result<String> {
    run(move || {
        let tools = js_bridge::js::from_json(&tools)?;
        let out = port::last_cacheable_tool_index(tools)?;
        js_bridge::js::to_json(&out)
    })
}

/// `hasValidContent`.
#[napi(js_name = "hasValidContent")]
pub fn has_valid_content(msg: String) -> napi::Result<String> {
    run(move || {
        let msg = js_bridge::js::from_json(&msg)?;
        let out = port::has_valid_content(msg)?;
        js_bridge::js::to_json(&out)
    })
}

/// `fixToolUseOrdering`.
#[napi(js_name = "fixToolUseOrdering")]
pub fn fix_tool_use_ordering(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::fix_tool_use_ordering(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeClaudePassthrough`.
#[napi(js_name = "normalizeClaudePassthrough")]
pub fn normalize_claude_passthrough(body: String, model: Option<String>) -> napi::Result<String> {
    run(move || {
        let mut body = js_bridge::js::from_json(&body)?;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::normalize_claude_passthrough(&mut body, model) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&body).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `ensureTrailingUserTurn`.
#[napi(js_name = "ensureTrailingUserTurn")]
pub fn ensure_trailing_user_turn(
    messages: String,
    original_last_role: String,
) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let original_last_role = js_bridge::js::from_json(&original_last_role)?;
        let out = port::ensure_trailing_user_turn(messages, original_last_role)?;
        js_bridge::js::to_json(&out)
    })
}

/// `anchorClaudeCache`.
#[napi(js_name = "anchorClaudeCache")]
pub fn anchor_claude_cache(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::anchor_claude_cache(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `hoistToolResultImages`.
#[napi(js_name = "hoistToolResultImages")]
pub fn hoist_tool_result_images(body: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let out = port::hoist_tool_result_images(body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `prepareClaudeRequest`.
#[napi(js_name = "prepareClaudeRequest")]
pub fn prepare_claude_request(
    body: String,
    provider: String,
    api_key: String,
    connection_id: String,
    raw_headers: String,
    session_id: String,
) -> napi::Result<String> {
    run(move || {
        let mut body = js_bridge::js::from_json(&body)?;
        let provider = js_bridge::js::from_json(&provider)?;
        let api_key = js_bridge::js::from_json(&api_key)?;
        let connection_id = js_bridge::js::from_json(&connection_id)?;
        let raw_headers = js_bridge::js::from_json(&raw_headers)?;
        let session_id = js_bridge::js::from_json(&session_id)?;
        let (ret, error): (serde_json::Value, Option<String>) = match port::prepare_claude_request(
            &mut body,
            provider,
            api_key,
            connection_id,
            raw_headers,
            session_id,
        ) {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&body).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
// `claude-signature` is linked in with `napi-compat`, which registers its own
// `rustAnythingWireInit`/`rustAnythingWireFlush` into this cdylib; whichever
// registration wins is link-order dependent (on Windows the dependency's wins,
// leaving this crate's WIRE unregistered). These two exports are therefore
// named uniquely; `index.cjs` calls them by these names.
#[napi(js_name = "claudeFormatWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
// See `claudeFormatWireInit` for why this is not `rustAnythingWireFlush`.
#[napi(js_name = "claudeFormatWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut js_bridge::wire::Reader, &mut js_bridge::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = js_bridge::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut js_bridge::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: js_bridge::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(js_bridge::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = js_bridge::wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_LAST_CACHEABLE_TOOL_INDEX_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_LAST_CACHEABLE_TOOL_INDEX_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `lastCacheableToolIndex` over the binary wire.
#[napi(js_name = "lastCacheableToolIndexWire")]
pub fn last_cacheable_tool_index_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tools: serde_json::Value = js_bridge::wire::read_value(r, &S_LAST_CACHEABLE_TOOL_INDEX_0)?;
        let out = &port::last_cacheable_tool_index(tools)?;
        js_bridge::wire::write_value(w, out, &S_LAST_CACHEABLE_TOOL_INDEX_OUT)?;
        Ok(())
    })
}

static S_HAS_VALID_CONTENT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_HAS_VALID_CONTENT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `hasValidContent` over the binary wire.
#[napi(js_name = "hasValidContentWire")]
pub fn has_valid_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let msg: serde_json::Value = js_bridge::wire::read_value(r, &S_HAS_VALID_CONTENT_0)?;
        let out = &port::has_valid_content(msg)?;
        js_bridge::wire::write_value(w, out, &S_HAS_VALID_CONTENT_OUT)?;
        Ok(())
    })
}

static S_FIX_TOOL_USE_ORDERING_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FIX_TOOL_USE_ORDERING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `fixToolUseOrdering` over the binary wire.
#[napi(js_name = "fixToolUseOrderingWire")]
pub fn fix_tool_use_ordering_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_FIX_TOOL_USE_ORDERING_0)?;
        let out = &port::fix_tool_use_ordering(messages)?;
        js_bridge::wire::write_value(w, out, &S_FIX_TOOL_USE_ORDERING_OUT)?;
        Ok(())
    })
}

static S_ENSURE_TRAILING_USER_TURN_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENSURE_TRAILING_USER_TURN_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ENSURE_TRAILING_USER_TURN_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `ensureTrailingUserTurn` over the binary wire.
#[napi(js_name = "ensureTrailingUserTurnWire")]
pub fn ensure_trailing_user_turn_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_ENSURE_TRAILING_USER_TURN_0)?;
        let original_last_role: serde_json::Value =
            js_bridge::wire::read_value(r, &S_ENSURE_TRAILING_USER_TURN_1)?;
        let out = &port::ensure_trailing_user_turn(messages, original_last_role)?;
        js_bridge::wire::write_value(w, out, &S_ENSURE_TRAILING_USER_TURN_OUT)?;
        Ok(())
    })
}

static S_ANCHOR_CLAUDE_CACHE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_ANCHOR_CLAUDE_CACHE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `anchorClaudeCache` over the binary wire.
#[napi(js_name = "anchorClaudeCacheWire")]
pub fn anchor_claude_cache_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_ANCHOR_CLAUDE_CACHE_0)?;
        let out = &port::anchor_claude_cache(body)?;
        js_bridge::wire::write_value(w, out, &S_ANCHOR_CLAUDE_CACHE_OUT)?;
        Ok(())
    })
}

static S_HOIST_TOOL_RESULT_IMAGES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_HOIST_TOOL_RESULT_IMAGES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `hoistToolResultImages` over the binary wire.
#[napi(js_name = "hoistToolResultImagesWire")]
pub fn hoist_tool_result_images_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_HOIST_TOOL_RESULT_IMAGES_0)?;
        let out = &port::hoist_tool_result_images(body)?;
        js_bridge::wire::write_value(w, out, &S_HOIST_TOOL_RESULT_IMAGES_OUT)?;
        Ok(())
    })
}
