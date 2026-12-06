//! JS bindings for `src/shared/constants/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

use crate::port;
use js_bridge::wire;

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

/// `getProviderModelsForMapping`.
#[napi(js_name = "getProviderModelsForMapping")]
pub fn get_provider_models_for_mapping(providers: String) -> napi::Result<String> {
    run(move || {
        let providers = js_bridge::js::from_json(&providers)?;
        let out = port::get_provider_models_for_mapping(providers)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildManagedMcpServers`.
#[napi(js_name = "buildManagedMcpServers")]
pub fn build_managed_mcp_servers(plugins: String) -> napi::Result<String> {
    run(move || {
        let plugins = js_bridge::js::from_json(&plugins)?;
        let out = port::build_managed_mcp_servers(plugins)?;
        js_bridge::js::to_json(&out)
    })
}

/// `keyAccessDeniedMessage`.
#[napi(js_name = "keyAccessDeniedMessage")]
pub fn key_access_denied_message(requested: String) -> napi::Result<String> {
    run(move || {
        let requested = js_bridge::js::from_json(&requested)?;
        let out = port::key_access_denied_message(requested)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getModelKind`.
#[napi(js_name = "getModelKind")]
pub fn get_model_kind(m: String, fallback: String) -> napi::Result<String> {
    run(move || {
        let m = js_bridge::js::from_json(&m)?;
        let fallback = js_bridge::js::from_json(&fallback)?;
        let out = port::get_model_kind(m, fallback)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isSttTransport`.
#[napi(js_name = "isSttTransport")]
pub fn is_stt_transport(transport: String) -> napi::Result<String> {
    run(move || {
        let transport = js_bridge::js::from_json(&transport)?;
        let out = port::is_stt_transport(transport)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isOpenAICompatibleProvider`.
#[napi(js_name = "isOpenAICompatibleProvider")]
pub fn is_open_ai_compatible_provider(provider_id: String) -> napi::Result<String> {
    run(move || {
        let provider_id = js_bridge::js::from_json(&provider_id)?;
        let out = port::is_open_ai_compatible_provider(provider_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isAnthropicCompatibleProvider`.
#[napi(js_name = "isAnthropicCompatibleProvider")]
pub fn is_anthropic_compatible_provider(provider_id: String) -> napi::Result<String> {
    run(move || {
        let provider_id = js_bridge::js::from_json(&provider_id)?;
        let out = port::is_anthropic_compatible_provider(provider_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isCustomEmbeddingProvider`.
#[napi(js_name = "isCustomEmbeddingProvider")]
pub fn is_custom_embedding_provider(provider_id: String) -> napi::Result<String> {
    run(move || {
        let provider_id = js_bridge::js::from_json(&provider_id)?;
        let out = port::is_custom_embedding_provider(provider_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getSkillRawUrl`.
#[napi(js_name = "getSkillRawUrl")]
pub fn get_skill_raw_url(id: String) -> napi::Result<String> {
    run(move || {
        let id = js_bridge::js::from_json(&id)?;
        let out = port::get_skill_raw_url(id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getSkillBlobUrl`.
#[napi(js_name = "getSkillBlobUrl")]
pub fn get_skill_blob_url(id: String) -> napi::Result<String> {
    run(move || {
        let id = js_bridge::js::from_json(&id)?;
        let out = port::get_skill_blob_url(id)?;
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

static S_GET_PROVIDER_MODELS_FOR_MAPPING_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_PROVIDER_MODELS_FOR_MAPPING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getProviderModelsForMapping` over the binary wire.
#[napi(js_name = "getProviderModelsForMappingWire")]
pub fn get_provider_models_for_mapping_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let providers: serde_json::Value =
            js_bridge::wire::read_value(r, &S_GET_PROVIDER_MODELS_FOR_MAPPING_0)?;
        let out = &port::get_provider_models_for_mapping(providers)?;
        js_bridge::wire::write_value(w, out, &S_GET_PROVIDER_MODELS_FOR_MAPPING_OUT)?;
        Ok(())
    })
}

static S_BUILD_MANAGED_MCP_SERVERS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_MANAGED_MCP_SERVERS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildManagedMcpServers` over the binary wire.
#[napi(js_name = "buildManagedMcpServersWire")]
pub fn build_managed_mcp_servers_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let plugins: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_MANAGED_MCP_SERVERS_0)?;
        let out = &port::build_managed_mcp_servers(plugins)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_MANAGED_MCP_SERVERS_OUT)?;
        Ok(())
    })
}

static S_KEY_ACCESS_DENIED_MESSAGE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_KEY_ACCESS_DENIED_MESSAGE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `keyAccessDeniedMessage` over the binary wire.
#[napi(js_name = "keyAccessDeniedMessageWire")]
pub fn key_access_denied_message_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let requested: serde_json::Value = js_bridge::wire::read_value(r, &S_KEY_ACCESS_DENIED_MESSAGE_0)?;
        let out = &port::key_access_denied_message(requested)?;
        js_bridge::wire::write_value(w, out, &S_KEY_ACCESS_DENIED_MESSAGE_OUT)?;
        Ok(())
    })
}

static S_GET_MODEL_KIND_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_MODEL_KIND_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getModelKind` over the binary wire.
#[napi(js_name = "getModelKindWire")]
pub fn get_model_kind_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let m: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_MODEL_KIND_0)?;
        let fallback: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &port::get_model_kind(m, fallback)?;
        js_bridge::wire::write_value(w, out, &S_GET_MODEL_KIND_OUT)?;
        Ok(())
    })
}

static S_IS_STT_TRANSPORT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_STT_TRANSPORT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isSttTransport` over the binary wire.
#[napi(js_name = "isSttTransportWire")]
pub fn is_stt_transport_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let transport: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_STT_TRANSPORT_0)?;
        let out = &port::is_stt_transport(transport)?;
        js_bridge::wire::write_value(w, out, &S_IS_STT_TRANSPORT_OUT)?;
        Ok(())
    })
}

static S_IS_OPEN_AI_COMPATIBLE_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_OPEN_AI_COMPATIBLE_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isOpenAICompatibleProvider` over the binary wire.
#[napi(js_name = "isOpenAICompatibleProviderWire")]
pub fn is_open_ai_compatible_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider_id: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_OPEN_AI_COMPATIBLE_PROVIDER_0)?;
        let out = &port::is_open_ai_compatible_provider(provider_id)?;
        js_bridge::wire::write_value(w, out, &S_IS_OPEN_AI_COMPATIBLE_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_IS_ANTHROPIC_COMPATIBLE_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_ANTHROPIC_COMPATIBLE_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isAnthropicCompatibleProvider` over the binary wire.
#[napi(js_name = "isAnthropicCompatibleProviderWire")]
pub fn is_anthropic_compatible_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider_id: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_ANTHROPIC_COMPATIBLE_PROVIDER_0)?;
        let out = &port::is_anthropic_compatible_provider(provider_id)?;
        js_bridge::wire::write_value(w, out, &S_IS_ANTHROPIC_COMPATIBLE_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_IS_CUSTOM_EMBEDDING_PROVIDER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_CUSTOM_EMBEDDING_PROVIDER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isCustomEmbeddingProvider` over the binary wire.
#[napi(js_name = "isCustomEmbeddingProviderWire")]
pub fn is_custom_embedding_provider_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider_id: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_CUSTOM_EMBEDDING_PROVIDER_0)?;
        let out = &port::is_custom_embedding_provider(provider_id)?;
        js_bridge::wire::write_value(w, out, &S_IS_CUSTOM_EMBEDDING_PROVIDER_OUT)?;
        Ok(())
    })
}

static S_GET_SKILL_RAW_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_SKILL_RAW_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getSkillRawUrl` over the binary wire.
#[napi(js_name = "getSkillRawUrlWire")]
pub fn get_skill_raw_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_SKILL_RAW_URL_0)?;
        let out = &port::get_skill_raw_url(id)?;
        js_bridge::wire::write_value(w, out, &S_GET_SKILL_RAW_URL_OUT)?;
        Ok(())
    })
}

static S_GET_SKILL_BLOB_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_SKILL_BLOB_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getSkillBlobUrl` over the binary wire.
#[napi(js_name = "getSkillBlobUrlWire")]
pub fn get_skill_blob_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_SKILL_BLOB_URL_0)?;
        let out = &port::get_skill_blob_url(id)?;
        js_bridge::wire::write_value(w, out, &S_GET_SKILL_BLOB_URL_OUT)?;
        Ok(())
    })
}
