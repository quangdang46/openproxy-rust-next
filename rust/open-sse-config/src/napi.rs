//! NAPI bridge for `open-sse/config/` — transition-only, compiled under
//! the `napi-compat` feature. Kept verbatim from the scaffold lib.rs so
//! `index.cjs` keeps working during the JS→Rust transition.

use napi_derive::napi;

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

/// `geminiCLIUserAgent`.
#[napi(js_name = "geminiCLIUserAgent")]
pub fn gemini_cli_user_agent(model: Option<String>) -> napi::Result<String> {
    run(move || {
        let out = crate::port::gemini_cli_user_agent(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getPlatformEnum`.
#[napi(js_name = "getPlatformEnum")]
pub fn get_platform_enum() -> napi::Result<String> {
    run(move || {
        let out = crate::port::get_platform_enum()?;
        js_bridge::js::to_json(&out)
    })
}

/// `getPlatformUserAgent`.
#[napi(js_name = "getPlatformUserAgent")]
pub fn get_platform_user_agent() -> napi::Result<String> {
    run(move || {
        let out = crate::port::get_platform_user_agent()?;
        js_bridge::js::to_json(&out)
    })
}

/// `supportsGrokCliReasoningEffort`.
#[napi(js_name = "supportsGrokCliReasoningEffort")]
pub fn supports_grok_cli_reasoning_effort(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::supports_grok_cli_reasoning_effort(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveDefaultProfileArn`.
#[napi(js_name = "resolveDefaultProfileArn")]
pub fn resolve_default_profile_arn(auth_method: String) -> napi::Result<String> {
    run(move || {
        let auth_method = js_bridge::js::from_json(&auth_method)?;
        let out = crate::port::resolve_default_profile_arn(auth_method)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeKiroUpstreamModelId`.
#[napi(js_name = "normalizeKiroUpstreamModelId")]
pub fn normalize_kiro_upstream_model_id(model: String) -> napi::Result<String> {
    run(move || {
        let out = crate::port::normalize_kiro_upstream_model_id(model)?;
        Ok(out)
    })
}

/// `resolveKiroModelIntent`.
#[napi(js_name = "resolveKiroModelIntent")]
pub fn resolve_kiro_model_intent(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::resolve_kiro_model_intent(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `applyKiroThinkingOverride`.
#[napi(js_name = "applyKiroThinkingOverride")]
pub fn apply_kiro_thinking_override(body: String, r#override: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let r#override = js_bridge::js::from_json(&r#override)?;
        let out = crate::port::apply_kiro_thinking_override(body, r#override)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveKiroThinkingBudget`.
#[napi(js_name = "resolveKiroThinkingBudget")]
pub fn resolve_kiro_thinking_budget(
    body: String,
    headers: String,
    model: Option<String>,
) -> napi::Result<Option<f64>> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let headers = js_bridge::js::from_json(&headers)?;
        let out = crate::port::resolve_kiro_thinking_budget(body, headers, model)?;
        Ok(out)
    })
}

/// `extractKiroEffortLevel`.
#[napi(js_name = "extractKiroEffortLevel")]
pub fn extract_kiro_effort_level(body: String, model: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::extract_kiro_effort_level(body, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildKiroAdditionalModelRequestFields`.
#[napi(js_name = "buildKiroAdditionalModelRequestFields")]
pub fn build_kiro_additional_model_request_fields(
    body: String,
    effort_path: Option<String>,
    model: String,
) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::build_kiro_additional_model_request_fields(body, effort_path, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveKiroEffortPath`.
#[napi(js_name = "resolveKiroEffortPath")]
pub fn resolve_kiro_effort_path(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::resolve_kiro_effort_path(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `supportsKiroAdditionalModelRequestFields`.
#[napi(js_name = "supportsKiroAdditionalModelRequestFields")]
pub fn supports_kiro_additional_model_request_fields(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::supports_kiro_additional_model_request_fields(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `usesKiroNativeGptEffort`.
#[napi(js_name = "usesKiroNativeGptEffort")]
pub fn uses_kiro_native_gpt_effort(body: String, model: String) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::uses_kiro_native_gpt_effort(body, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildKiroAdditionalModelRequestFieldsForModel`.
#[napi(js_name = "buildKiroAdditionalModelRequestFieldsForModel")]
pub fn build_kiro_additional_model_request_fields_for_model(
    body: String,
    model: String,
) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::build_kiro_additional_model_request_fields_for_model(body, model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isThinkingEnabled`.
#[napi(js_name = "isThinkingEnabled")]
pub fn is_thinking_enabled(
    body: String,
    headers: String,
    model: Option<String>,
) -> napi::Result<bool> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let headers = js_bridge::js::from_json(&headers)?;
        let out = crate::port::is_thinking_enabled(body, headers, model)?;
        Ok(out)
    })
}

/// `isAgenticModel`.
#[napi(js_name = "isAgenticModel")]
pub fn is_agentic_model(model: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::is_agentic_model(model)?;
        Ok(out)
    })
}

/// `stripAgenticSuffix`.
#[napi(js_name = "stripAgenticSuffix")]
pub fn strip_agentic_suffix(model: String) -> napi::Result<String> {
    run(move || {
        let out = crate::port::strip_agentic_suffix(model)?;
        Ok(out)
    })
}

/// `isThinkingModel`.
#[napi(js_name = "isThinkingModel")]
pub fn is_thinking_model(model: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::is_thinking_model(model)?;
        Ok(out)
    })
}

/// `stripThinkingSuffix`.
#[napi(js_name = "stripThinkingSuffix")]
pub fn strip_thinking_suffix(model: String) -> napi::Result<String> {
    run(move || {
        let out = crate::port::strip_thinking_suffix(model)?;
        Ok(out)
    })
}

/// `resolveKiroModel`.
#[napi(js_name = "resolveKiroModel")]
pub fn resolve_kiro_model(model: String) -> napi::Result<String> {
    run(move || {
        let out = crate::port::resolve_kiro_model(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildThinkingSystemPrefix`.
#[napi(js_name = "buildThinkingSystemPrefix")]
pub fn build_thinking_system_prefix(budget: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = crate::port::build_thinking_system_prefix(budget)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getModelInfo`.
#[napi(js_name = "getModelInfo")]
pub fn get_model_info(_model_id: String) -> napi::Result<String> {
    run(move || {
        let _model_id = js_bridge::js::from_json(&_model_id)?;
        let out = crate::port::get_model_info(_model_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveOllamaLocalHost`.
#[napi(js_name = "resolveOllamaLocalHost")]
pub fn resolve_ollama_local_host(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = crate::port::resolve_ollama_local_host(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveXiaomiTokenplanBaseUrl`.
#[napi(js_name = "resolveXiaomiTokenplanBaseUrl")]
pub fn resolve_xiaomi_tokenplan_base_url(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = crate::port::resolve_xiaomi_tokenplan_base_url(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveRetryEntry`.
#[napi(js_name = "resolveRetryEntry")]
pub fn resolve_retry_entry(entry: String) -> napi::Result<String> {
    run(move || {
        let entry = js_bridge::js::from_json(&entry)?;
        let out = crate::port::resolve_retry_entry(entry)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getTtsVoicesForModel`.
#[napi(js_name = "getTtsVoicesForModel")]
pub fn get_tts_voices_for_model(provider: String, model_id: String) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let model_id = js_bridge::js::from_json(&model_id)?;
        let out = crate::port::get_tts_voices_for_model(provider, model_id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildTtsProviderModels`.
#[napi(js_name = "buildTtsProviderModels")]
pub fn build_tts_provider_models() -> napi::Result<String> {
    run(move || {
        let out = crate::port::build_tts_provider_models()?;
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
    f: impl FnOnce(&mut crate::wire::Reader, &mut crate::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = crate::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut crate::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: crate::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(crate::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = crate::wire::Writer::default();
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

static S_GEMINI_CLI_USER_AGENT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `geminiCLIUserAgent` over the binary wire.
#[napi(js_name = "geminiCLIUserAgentWire")]
pub fn gemini_cli_user_agent_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &crate::port::gemini_cli_user_agent(model)?;
        crate::wire::write_value(w, out, &S_GEMINI_CLI_USER_AGENT_OUT)?;
        Ok(())
    })
}

static S_GET_PLATFORM_ENUM_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getPlatformEnum` over the binary wire.
#[napi(js_name = "getPlatformEnumWire")]
pub fn get_platform_enum_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &crate::port::get_platform_enum()?;
        crate::wire::write_value(w, out, &S_GET_PLATFORM_ENUM_OUT)?;
        Ok(())
    })
}

static S_GET_PLATFORM_USER_AGENT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getPlatformUserAgent` over the binary wire.
#[napi(js_name = "getPlatformUserAgentWire")]
pub fn get_platform_user_agent_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &crate::port::get_platform_user_agent()?;
        crate::wire::write_value(w, out, &S_GET_PLATFORM_USER_AGENT_OUT)?;
        Ok(())
    })
}

static S_SUPPORTS_GROK_CLI_REASONING_EFFORT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_SUPPORTS_GROK_CLI_REASONING_EFFORT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `supportsGrokCliReasoningEffort` over the binary wire.
#[napi(js_name = "supportsGrokCliReasoningEffortWire")]
pub fn supports_grok_cli_reasoning_effort_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value =
            crate::wire::read_value(r, &S_SUPPORTS_GROK_CLI_REASONING_EFFORT_0)?;
        let out = &crate::port::supports_grok_cli_reasoning_effort(model)?;
        crate::wire::write_value(w, out, &S_SUPPORTS_GROK_CLI_REASONING_EFFORT_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_DEFAULT_PROFILE_ARN_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_DEFAULT_PROFILE_ARN_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveDefaultProfileArn` over the binary wire.
#[napi(js_name = "resolveDefaultProfileArnWire")]
pub fn resolve_default_profile_arn_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let auth_method: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_DEFAULT_PROFILE_ARN_0)?;
        let out = &crate::port::resolve_default_profile_arn(auth_method)?;
        crate::wire::write_value(w, out, &S_RESOLVE_DEFAULT_PROFILE_ARN_OUT)?;
        Ok(())
    })
}

/// `normalizeKiroUpstreamModelId` over the binary wire.
#[napi(js_name = "normalizeKiroUpstreamModelIdWire")]
pub fn normalize_kiro_upstream_model_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::normalize_kiro_upstream_model_id(model)?;
        w.string16(out);
        Ok(())
    })
}

static S_RESOLVE_KIRO_MODEL_INTENT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_KIRO_MODEL_INTENT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveKiroModelIntent` over the binary wire.
#[napi(js_name = "resolveKiroModelIntentWire")]
pub fn resolve_kiro_model_intent_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_KIRO_MODEL_INTENT_0)?;
        let out = &crate::port::resolve_kiro_model_intent(model)?;
        crate::wire::write_value(w, out, &S_RESOLVE_KIRO_MODEL_INTENT_OUT)?;
        Ok(())
    })
}

static S_APPLY_KIRO_THINKING_OVERRIDE_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_KIRO_THINKING_OVERRIDE_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_KIRO_THINKING_OVERRIDE_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `applyKiroThinkingOverride` over the binary wire.
#[napi(js_name = "applyKiroThinkingOverrideWire")]
pub fn apply_kiro_thinking_override_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = crate::wire::read_value(r, &S_APPLY_KIRO_THINKING_OVERRIDE_0)?;
        let r#override: serde_json::Value = crate::wire::read_value(r, &S_APPLY_KIRO_THINKING_OVERRIDE_1)?;
        let out = &crate::port::apply_kiro_thinking_override(body, r#override)?;
        crate::wire::write_value(w, out, &S_APPLY_KIRO_THINKING_OVERRIDE_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_KIRO_THINKING_BUDGET_0: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveKiroThinkingBudget` over the binary wire.
#[napi(js_name = "resolveKiroThinkingBudgetWire")]
pub fn resolve_kiro_thinking_budget_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_KIRO_THINKING_BUDGET_0)?;
        let headers: Option<serde_json::Value> = crate::wire::read_dyn_opt(r)?;
        let model: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &crate::port::resolve_kiro_thinking_budget(body, headers, model)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_EXTRACT_KIRO_EFFORT_LEVEL_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_EXTRACT_KIRO_EFFORT_LEVEL_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_EXTRACT_KIRO_EFFORT_LEVEL_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `extractKiroEffortLevel` over the binary wire.
#[napi(js_name = "extractKiroEffortLevelWire")]
pub fn extract_kiro_effort_level_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = crate::wire::read_value(r, &S_EXTRACT_KIRO_EFFORT_LEVEL_0)?;
        let model: serde_json::Value = crate::wire::read_value(r, &S_EXTRACT_KIRO_EFFORT_LEVEL_1)?;
        let out = &crate::port::extract_kiro_effort_level(body, model)?;
        crate::wire::write_value(w, out, &S_EXTRACT_KIRO_EFFORT_LEVEL_OUT)?;
        Ok(())
    })
}

static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_2: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `buildKiroAdditionalModelRequestFields` over the binary wire.
#[napi(js_name = "buildKiroAdditionalModelRequestFieldsWire")]
pub fn build_kiro_additional_model_request_fields_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value =
            crate::wire::read_value(r, &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_0)?;
        let effort_path: Option<String> = r.opt_js(|r| r.string16())?;
        let model: serde_json::Value =
            crate::wire::read_value(r, &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_2)?;
        let out = &crate::port::build_kiro_additional_model_request_fields(body, effort_path, model)?;
        crate::wire::write_value(w, out, &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_KIRO_EFFORT_PATH_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_KIRO_EFFORT_PATH_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveKiroEffortPath` over the binary wire.
#[napi(js_name = "resolveKiroEffortPathWire")]
pub fn resolve_kiro_effort_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_KIRO_EFFORT_PATH_0)?;
        let out = &crate::port::resolve_kiro_effort_path(model)?;
        crate::wire::write_value(w, out, &S_RESOLVE_KIRO_EFFORT_PATH_OUT)?;
        Ok(())
    })
}

static S_SUPPORTS_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_SUPPORTS_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `supportsKiroAdditionalModelRequestFields` over the binary wire.
#[napi(js_name = "supportsKiroAdditionalModelRequestFieldsWire")]
pub fn supports_kiro_additional_model_request_fields_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value =
            crate::wire::read_value(r, &S_SUPPORTS_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_0)?;
        let out = &crate::port::supports_kiro_additional_model_request_fields(model)?;
        crate::wire::write_value(w, out, &S_SUPPORTS_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_OUT)?;
        Ok(())
    })
}

static S_USES_KIRO_NATIVE_GPT_EFFORT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_USES_KIRO_NATIVE_GPT_EFFORT_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_USES_KIRO_NATIVE_GPT_EFFORT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `usesKiroNativeGptEffort` over the binary wire.
#[napi(js_name = "usesKiroNativeGptEffortWire")]
pub fn uses_kiro_native_gpt_effort_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = crate::wire::read_value(r, &S_USES_KIRO_NATIVE_GPT_EFFORT_0)?;
        let model: serde_json::Value = crate::wire::read_value(r, &S_USES_KIRO_NATIVE_GPT_EFFORT_1)?;
        let out = &crate::port::uses_kiro_native_gpt_effort(body, model)?;
        crate::wire::write_value(w, out, &S_USES_KIRO_NATIVE_GPT_EFFORT_OUT)?;
        Ok(())
    })
}

static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `buildKiroAdditionalModelRequestFieldsForModel` over the binary wire.
#[napi(js_name = "buildKiroAdditionalModelRequestFieldsForModelWire")]
pub fn build_kiro_additional_model_request_fields_for_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value =
            crate::wire::read_value(r, &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_0)?;
        let model: serde_json::Value =
            crate::wire::read_value(r, &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_1)?;
        let out = &crate::port::build_kiro_additional_model_request_fields_for_model(body, model)?;
        crate::wire::write_value(
            w,
            out,
            &S_BUILD_KIRO_ADDITIONAL_MODEL_REQUEST_FIELDS_FOR_MODEL_OUT,
        )?;
        Ok(())
    })
}

static S_IS_THINKING_ENABLED_0: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `isThinkingEnabled` over the binary wire.
#[napi(js_name = "isThinkingEnabledWire")]
pub fn is_thinking_enabled_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = crate::wire::read_value(r, &S_IS_THINKING_ENABLED_0)?;
        let headers: Option<serde_json::Value> = crate::wire::read_dyn_opt(r)?;
        let model: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &crate::port::is_thinking_enabled(body, headers, model)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isAgenticModel` over the binary wire.
#[napi(js_name = "isAgenticModelWire")]
pub fn is_agentic_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::is_agentic_model(model)?;
        w.bool(*out);
        Ok(())
    })
}

/// `stripAgenticSuffix` over the binary wire.
#[napi(js_name = "stripAgenticSuffixWire")]
pub fn strip_agentic_suffix_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::strip_agentic_suffix(model)?;
        w.string16(out);
        Ok(())
    })
}

/// `isThinkingModel` over the binary wire.
#[napi(js_name = "isThinkingModelWire")]
pub fn is_thinking_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::is_thinking_model(model)?;
        w.bool(*out);
        Ok(())
    })
}

/// `stripThinkingSuffix` over the binary wire.
#[napi(js_name = "stripThinkingSuffixWire")]
pub fn strip_thinking_suffix_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::strip_thinking_suffix(model)?;
        w.string16(out);
        Ok(())
    })
}

static S_RESOLVE_KIRO_MODEL_OUT: crate::wire::Schema = crate::wire::Schema::Obj(&[
    ("upstream", crate::wire::Schema::Str16),
    ("agentic", crate::wire::Schema::Bool),
    ("thinking", crate::wire::Schema::Bool),
]);

/// `resolveKiroModel` over the binary wire.
#[napi(js_name = "resolveKiroModelWire")]
pub fn resolve_kiro_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: String = r.string16()?;
        let out = &crate::port::resolve_kiro_model(model)?;
        crate::wire::write_value(w, out, &S_RESOLVE_KIRO_MODEL_OUT)?;
        Ok(())
    })
}

static S_BUILD_THINKING_SYSTEM_PREFIX_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `buildThinkingSystemPrefix` over the binary wire.
#[napi(js_name = "buildThinkingSystemPrefixWire")]
pub fn build_thinking_system_prefix_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let budget: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &crate::port::build_thinking_system_prefix(budget)?;
        crate::wire::write_value(w, out, &S_BUILD_THINKING_SYSTEM_PREFIX_OUT)?;
        Ok(())
    })
}

static S_GET_MODEL_INFO_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_MODEL_INFO_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getModelInfo` over the binary wire.
#[napi(js_name = "getModelInfoWire")]
pub fn get_model_info_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let _model_id: serde_json::Value = crate::wire::read_value(r, &S_GET_MODEL_INFO_0)?;
        let out = &crate::port::get_model_info(_model_id)?;
        crate::wire::write_value(w, out, &S_GET_MODEL_INFO_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_OLLAMA_LOCAL_HOST_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_OLLAMA_LOCAL_HOST_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveOllamaLocalHost` over the binary wire.
#[napi(js_name = "resolveOllamaLocalHostWire")]
pub fn resolve_ollama_local_host_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_OLLAMA_LOCAL_HOST_0)?;
        let out = &crate::port::resolve_ollama_local_host(credentials)?;
        crate::wire::write_value(w, out, &S_RESOLVE_OLLAMA_LOCAL_HOST_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_XIAOMI_TOKENPLAN_BASE_URL_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_XIAOMI_TOKENPLAN_BASE_URL_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveXiaomiTokenplanBaseUrl` over the binary wire.
#[napi(js_name = "resolveXiaomiTokenplanBaseUrlWire")]
pub fn resolve_xiaomi_tokenplan_base_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let credentials: serde_json::Value =
            crate::wire::read_value(r, &S_RESOLVE_XIAOMI_TOKENPLAN_BASE_URL_0)?;
        let out = &crate::port::resolve_xiaomi_tokenplan_base_url(credentials)?;
        crate::wire::write_value(w, out, &S_RESOLVE_XIAOMI_TOKENPLAN_BASE_URL_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_RETRY_ENTRY_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_RESOLVE_RETRY_ENTRY_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `resolveRetryEntry` over the binary wire.
#[napi(js_name = "resolveRetryEntryWire")]
pub fn resolve_retry_entry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let entry: serde_json::Value = crate::wire::read_value(r, &S_RESOLVE_RETRY_ENTRY_0)?;
        let out = &crate::port::resolve_retry_entry(entry)?;
        crate::wire::write_value(w, out, &S_RESOLVE_RETRY_ENTRY_OUT)?;
        Ok(())
    })
}

static S_GET_TTS_VOICES_FOR_MODEL_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_TTS_VOICES_FOR_MODEL_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_TTS_VOICES_FOR_MODEL_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getTtsVoicesForModel` over the binary wire.
#[napi(js_name = "getTtsVoicesForModelWire")]
pub fn get_tts_voices_for_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value = crate::wire::read_value(r, &S_GET_TTS_VOICES_FOR_MODEL_0)?;
        let model_id: serde_json::Value = crate::wire::read_value(r, &S_GET_TTS_VOICES_FOR_MODEL_1)?;
        let out = &crate::port::get_tts_voices_for_model(provider, model_id)?;
        crate::wire::write_value(w, out, &S_GET_TTS_VOICES_FOR_MODEL_OUT)?;
        Ok(())
    })
}

static S_BUILD_TTS_PROVIDER_MODELS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `buildTtsProviderModels` over the binary wire.
#[napi(js_name = "buildTtsProviderModelsWire")]
pub fn build_tts_provider_models_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &crate::port::build_tts_provider_models()?;
        crate::wire::write_value(w, out, &S_BUILD_TTS_PROVIDER_MODELS_OUT)?;
        Ok(())
    })
}
