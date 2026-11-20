//! JS bindings for `open-sse/shared/qoder/contextTier.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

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

/// `parseTierTokenCount`.
#[napi(js_name = "parseTierTokenCount")]
pub fn parse_tier_token_count(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::parse_tier_token_count(value)?;
        crate::js::to_json(&out)
    })
}

/// `getQoderContextTiers`.
#[napi(js_name = "getQoderContextTiers")]
pub fn get_qoder_context_tiers(model_config: String) -> napi::Result<String> {
    run(move || {
        let model_config = crate::js::from_json(&model_config)?;
        let out = port::get_qoder_context_tiers(model_config)?;
        crate::js::to_json(&out)
    })
}

/// `estimateQoderPromptTokens`.
#[napi(js_name = "estimateQoderPromptTokens")]
pub fn estimate_qoder_prompt_tokens(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::estimate_qoder_prompt_tokens(arg0)?;
        crate::js::to_json(&out)
    })
}

/// `resolveQoderContextTier`.
#[napi(js_name = "resolveQoderContextTier")]
pub fn resolve_qoder_context_tier(
    model_config: String,
    prompt: String,
    options: String,
) -> napi::Result<String> {
    run(move || {
        let model_config = crate::js::from_json(&model_config)?;
        let prompt = crate::js::from_json(&prompt)?;
        let options = crate::js::from_json(&options)?;
        let out = port::resolve_qoder_context_tier(model_config, prompt, options)?;
        crate::js::to_json(&out)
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
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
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
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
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

static S_PARSE_TIER_TOKEN_COUNT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_TIER_TOKEN_COUNT_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseTierTokenCount` over the binary wire.
#[napi(js_name = "parseTierTokenCountWire")]
pub fn parse_tier_token_count_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_TIER_TOKEN_COUNT_0)?;
        let out = &port::parse_tier_token_count(value)?;
        wire::write_value(w, out, &S_PARSE_TIER_TOKEN_COUNT_OUT)?;
        Ok(())
    })
}

static S_GET_QODER_CONTEXT_TIERS_0: wire::Schema = wire::Schema::Dyn;
static S_GET_QODER_CONTEXT_TIERS_OUT: wire::Schema = wire::Schema::Dyn;

/// `getQoderContextTiers` over the binary wire.
#[napi(js_name = "getQoderContextTiersWire")]
pub fn get_qoder_context_tiers_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model_config: serde_json::Value = wire::read_value(r, &S_GET_QODER_CONTEXT_TIERS_0)?;
        let out = &port::get_qoder_context_tiers(model_config)?;
        wire::write_value(w, out, &S_GET_QODER_CONTEXT_TIERS_OUT)?;
        Ok(())
    })
}

static S_ESTIMATE_QODER_PROMPT_TOKENS_OUT: wire::Schema = wire::Schema::Dyn;

/// `estimateQoderPromptTokens` over the binary wire.
#[napi(js_name = "estimateQoderPromptTokensWire")]
pub fn estimate_qoder_prompt_tokens_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = wire::read_dyn(r)?;
        let out = &port::estimate_qoder_prompt_tokens(arg0)?;
        wire::write_value(w, out, &S_ESTIMATE_QODER_PROMPT_TOKENS_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_QODER_CONTEXT_TIER_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_QODER_CONTEXT_TIER_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_QODER_CONTEXT_TIER_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    (
        "tier",
        wire::Schema::Obj(&[
            ("name", wire::Schema::Dyn),
            ("tokenCount", wire::Schema::Dyn),
            ("isDefault", wire::Schema::Dyn),
        ]),
    ),
    ("estimatedTokens", wire::Schema::Num),
    ("reason", wire::Schema::Str16),
]));

/// `resolveQoderContextTier` over the binary wire.
#[napi(js_name = "resolveQoderContextTierWire")]
pub fn resolve_qoder_context_tier_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model_config: serde_json::Value = wire::read_value(r, &S_RESOLVE_QODER_CONTEXT_TIER_0)?;
        let prompt: serde_json::Value = wire::read_value(r, &S_RESOLVE_QODER_CONTEXT_TIER_1)?;
        let options: serde_json::Value = wire::read_dyn(r)?;
        let out = &port::resolve_qoder_context_tier(model_config, prompt, options)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_RESOLVE_QODER_CONTEXT_TIER_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}
