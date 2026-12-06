//! NAPI bindings for the rust-anything scaffold, preserved verbatim for
//! the `napi-compat` transition feature (see `Cargo.toml`). Regenerate-era
//! code — do not extend; scheduled for deletion with the feature.

#![allow(non_snake_case)]
#![allow(dead_code)]

use napi_derive::napi;

#[allow(unused_imports)]
use serde_json::Value;

use crate::port;
use js_bridge::wire;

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

/// `parseChatGptWebFirstPartyModuleContract`.
#[napi(js_name = "parseChatGptWebFirstPartyModuleContract")]
pub fn parse_chat_gpt_web_first_party_module_contract(source: String) -> napi::Result<String> {
    run(move || {
        let source = js_bridge::js::from_json(&source)?;
        let out = port::parse_chat_gpt_web_first_party_module_contract(source)?;
        js_bridge::js::to_json(&out)
    })
}

/// `collectChatGptWebFirstPartyAssetCandidates`.
#[napi(js_name = "collectChatGptWebFirstPartyAssetCandidates")]
pub fn collect_chat_gpt_web_first_party_asset_candidates(
    resource_urls: String,
    module_preload_urls: String,
) -> napi::Result<String> {
    run(move || {
        let resource_urls = js_bridge::js::from_json(&resource_urls)?;
        let module_preload_urls = js_bridge::js::from_json(&module_preload_urls)?;
        let out = port::collect_chat_gpt_web_first_party_asset_candidates(
            resource_urls,
            module_preload_urls,
        )?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractChatGptWebFirstPartyAssetReferences`.
#[napi(js_name = "extractChatGptWebFirstPartyAssetReferences")]
pub fn extract_chat_gpt_web_first_party_asset_references(
    source: String,
    parent_asset_url: String,
) -> napi::Result<String> {
    run(move || {
        let source = js_bridge::js::from_json(&source)?;
        let parent_asset_url = js_bridge::js::from_json(&parent_asset_url)?;
        let out =
            port::extract_chat_gpt_web_first_party_asset_references(source, parent_asset_url)?;
        js_bridge::js::to_json(&out)
    })
}

/// `describeBridgeLoadFailure`.
#[napi(js_name = "describeBridgeLoadFailure")]
pub fn describe_bridge_load_failure(signals: String) -> napi::Result<String> {
    run(move || {
        let signals = js_bridge::js::from_json(&signals)?;
        let out = port::describe_bridge_load_failure(signals)?;
        js_bridge::js::to_json(&out)
    })
}

/// `directModel`.
#[napi(js_name = "directModel")]
pub fn direct_model(selection: String) -> napi::Result<String> {
    run(move || {
        let selection = js_bridge::js::from_json(&selection)?;
        let out = port::direct_model(selection)?;
        js_bridge::js::to_json(&out)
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

static S_PARSE_CHAT_GPT_WEB_FIRST_PARTY_MODULE_CONTRACT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_CHAT_GPT_WEB_FIRST_PARTY_MODULE_CONTRACT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseChatGptWebFirstPartyModuleContract` over the binary wire.
#[napi(js_name = "parseChatGptWebFirstPartyModuleContractWire")]
pub fn parse_chat_gpt_web_first_party_module_contract_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let source: serde_json::Value =
            js_bridge::wire::read_value(r, &S_PARSE_CHAT_GPT_WEB_FIRST_PARTY_MODULE_CONTRACT_0)?;
        let out = &port::parse_chat_gpt_web_first_party_module_contract(source)?;
        js_bridge::wire::write_value(
            w,
            out,
            &S_PARSE_CHAT_GPT_WEB_FIRST_PARTY_MODULE_CONTRACT_OUT,
        )?;
        Ok(())
    })
}

static S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `collectChatGptWebFirstPartyAssetCandidates` over the binary wire.
#[napi(js_name = "collectChatGptWebFirstPartyAssetCandidatesWire")]
pub fn collect_chat_gpt_web_first_party_asset_candidates_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let resource_urls: serde_json::Value =
            js_bridge::wire::read_value(r, &S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_0)?;
        let module_preload_urls: serde_json::Value =
            js_bridge::wire::read_value(r, &S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_1)?;
        let out = &port::collect_chat_gpt_web_first_party_asset_candidates(
            resource_urls,
            module_preload_urls,
        )?;
        js_bridge::wire::write_value(
            w,
            out,
            &S_COLLECT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_CANDIDATES_OUT,
        )?;
        Ok(())
    })
}

static S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractChatGptWebFirstPartyAssetReferences` over the binary wire.
#[napi(js_name = "extractChatGptWebFirstPartyAssetReferencesWire")]
pub fn extract_chat_gpt_web_first_party_asset_references_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let source: serde_json::Value =
            js_bridge::wire::read_value(r, &S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_0)?;
        let parent_asset_url: serde_json::Value =
            js_bridge::wire::read_value(r, &S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_1)?;
        let out =
            &port::extract_chat_gpt_web_first_party_asset_references(source, parent_asset_url)?;
        js_bridge::wire::write_value(
            w,
            out,
            &S_EXTRACT_CHAT_GPT_WEB_FIRST_PARTY_ASSET_REFERENCES_OUT,
        )?;
        Ok(())
    })
}

static S_DESCRIBE_BRIDGE_LOAD_FAILURE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DESCRIBE_BRIDGE_LOAD_FAILURE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `describeBridgeLoadFailure` over the binary wire.
#[napi(js_name = "describeBridgeLoadFailureWire")]
pub fn describe_bridge_load_failure_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let signals: serde_json::Value = js_bridge::wire::read_value(r, &S_DESCRIBE_BRIDGE_LOAD_FAILURE_0)?;
        let out = &port::describe_bridge_load_failure(signals)?;
        js_bridge::wire::write_value(w, out, &S_DESCRIBE_BRIDGE_LOAD_FAILURE_OUT)?;
        Ok(())
    })
}

static S_DIRECT_MODEL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DIRECT_MODEL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `directModel` over the binary wire.
#[napi(js_name = "directModelWire")]
pub fn direct_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let selection: serde_json::Value = js_bridge::wire::read_value(r, &S_DIRECT_MODEL_0)?;
        let out = &port::direct_model(selection)?;
        js_bridge::wire::write_value(w, out, &S_DIRECT_MODEL_OUT)?;
        Ok(())
    })
}
