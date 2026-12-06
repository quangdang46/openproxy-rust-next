//! NAPI bridge for `open-sse/services/usage/` — transition-only,
//! compiled under the `napi-compat` feature. Kept verbatim from the
//! scaffold lib.rs so `index.cjs` keeps working during the JS→Rust
//! transition.

use napi_derive::napi;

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

/// `parseWeeklyQuotaSummary`.
#[napi(js_name = "parseWeeklyQuotaSummary")]
pub fn parse_weekly_quota_summary(data: String) -> napi::Result<String> {
    run(move || {
        let data = js_bridge::js::from_json(&data)?;
        let out = crate::port::parse_weekly_quota_summary(data)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseClaudeResetGrants`.
#[napi(js_name = "parseClaudeResetGrants")]
pub fn parse_claude_reset_grants(block: String) -> napi::Result<String> {
    run(move || {
        let block = js_bridge::js::from_json(&block)?;
        let out = crate::port::parse_claude_reset_grants(block)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseGlmQuotaResponse`.
#[napi(js_name = "parseGlmQuotaResponse")]
pub fn parse_glm_quota_response(json_in: String) -> napi::Result<String> {
    run(move || {
        let json_in = js_bridge::js::from_json(&json_in)?;
        let out = crate::port::parse_glm_quota_response(json_in)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseGrokCliBilling`.
#[napi(js_name = "parseGrokCliBilling")]
pub fn parse_grok_cli_billing(billing: String, user: String) -> napi::Result<String> {
    run(move || {
        let billing = js_bridge::js::from_json(&billing)?;
        let user = js_bridge::js::from_json(&user)?;
        let out = crate::port::parse_grok_cli_billing(billing, user)?;
        js_bridge::js::to_json(&out)
    })
}

/// `probeFrameHeader`.
#[napi(js_name = "probeFrameHeader")]
pub fn probe_frame_header(buffer: String, offset: Option<f64>) -> napi::Result<String> {
    run(move || {
        let buffer = js_bridge::js::from_json(&buffer)?;
        let out = crate::port::probe_frame_header(buffer, offset)?;
        js_bridge::js::to_json(&out)
    })
}

/// `decodeGrokCreditsFrame`.
#[napi(js_name = "decodeGrokCreditsFrame")]
pub fn decode_grok_credits_frame(buffer: String) -> napi::Result<String> {
    run(move || {
        let buffer = js_bridge::js::from_json(&buffer)?;
        let out = crate::port::decode_grok_credits_frame(buffer)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatKimiUsageError`.
#[napi(js_name = "formatKimiUsageError")]
pub fn format_kimi_usage_error(status: String, response_text: String) -> napi::Result<String> {
    run(move || {
        let status = js_bridge::js::from_json(&status)?;
        let response_text = js_bridge::js::from_json(&response_text)?;
        let out = crate::port::format_kimi_usage_error(status, response_text)?;
        js_bridge::js::to_json(&out)
    })
}

/// `U`.
#[napi(js_name = "U")]
pub fn u(id: String) -> napi::Result<String> {
    run(move || {
        let id = js_bridge::js::from_json(&id)?;
        let out = crate::port::u(id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toFiniteNumber`.
#[napi(js_name = "toFiniteNumber")]
pub fn to_finite_number(value: String, fallback: Option<f64>) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = crate::port::to_finite_number(value, fallback)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeCloudCodeProjectId`.
#[napi(js_name = "normalizeCloudCodeProjectId")]
pub fn normalize_cloud_code_project_id(project: String) -> napi::Result<String> {
    run(move || {
        let project = js_bridge::js::from_json(&project)?;
        let out = crate::port::normalize_cloud_code_project_id(project)?;
        js_bridge::js::to_json(&out)
    })
}

/// `formatZedPlanLabel`.
#[napi(js_name = "formatZedPlanLabel")]
pub fn format_zed_plan_label(raw_plan: String) -> napi::Result<String> {
    run(move || {
        let raw_plan = js_bridge::js::from_json(&raw_plan)?;
        let out = crate::port::format_zed_plan_label(raw_plan)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseZedUsageLimit`.
#[napi(js_name = "parseZedUsageLimit")]
pub fn parse_zed_usage_limit(limit: String) -> napi::Result<String> {
    run(move || {
        let limit = js_bridge::js::from_json(&limit)?;
        let out = crate::port::parse_zed_usage_limit(limit)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isZedTokenBillingModelRequestsLimit`.
#[napi(js_name = "isZedTokenBillingModelRequestsLimit")]
pub fn is_zed_token_billing_model_requests_limit(limit_raw: String) -> napi::Result<String> {
    run(move || {
        let limit_raw = js_bridge::js::from_json(&limit_raw)?;
        let out = crate::port::is_zed_token_billing_model_requests_limit(limit_raw)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseZedAuthenticatedUserUsage`.
#[napi(js_name = "parseZedAuthenticatedUserUsage")]
pub fn parse_zed_authenticated_user_usage(user_info: String) -> napi::Result<String> {
    run(move || {
        let user_info = js_bridge::js::from_json(&user_info)?;
        let out = crate::port::parse_zed_authenticated_user_usage(user_info)?;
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

static S_PARSE_WEEKLY_QUOTA_SUMMARY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseWeeklyQuotaSummary` over the binary wire.
#[napi(js_name = "parseWeeklyQuotaSummaryWire")]
pub fn parse_weekly_quota_summary_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &crate::port::parse_weekly_quota_summary(data)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_WEEKLY_QUOTA_SUMMARY_OUT)?;
        Ok(())
    })
}

static S_PARSE_CLAUDE_RESET_GRANTS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_CLAUDE_RESET_GRANTS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseClaudeResetGrants` over the binary wire.
#[napi(js_name = "parseClaudeResetGrantsWire")]
pub fn parse_claude_reset_grants_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let block: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_CLAUDE_RESET_GRANTS_0)?;
        let out = &crate::port::parse_claude_reset_grants(block)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_CLAUDE_RESET_GRANTS_OUT)?;
        Ok(())
    })
}

static S_PARSE_GLM_QUOTA_RESPONSE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_GLM_QUOTA_RESPONSE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseGlmQuotaResponse` over the binary wire.
#[napi(js_name = "parseGlmQuotaResponseWire")]
pub fn parse_glm_quota_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let json_in: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_GLM_QUOTA_RESPONSE_0)?;
        let out = &crate::port::parse_glm_quota_response(json_in)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_GLM_QUOTA_RESPONSE_OUT)?;
        Ok(())
    })
}

static S_PARSE_GROK_CLI_BILLING_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_GROK_CLI_BILLING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseGrokCliBilling` over the binary wire.
#[napi(js_name = "parseGrokCliBillingWire")]
pub fn parse_grok_cli_billing_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let billing: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_GROK_CLI_BILLING_0)?;
        let user: Option<serde_json::Value> = js_bridge::wire::read_dyn_opt(r)?;
        let out = &crate::port::parse_grok_cli_billing(billing, user)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_GROK_CLI_BILLING_OUT)?;
        Ok(())
    })
}

static S_PROBE_FRAME_HEADER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PROBE_FRAME_HEADER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::OptJs(&js_bridge::wire::Schema::Obj(&[
    ("flag", js_bridge::wire::Schema::Num),
    ("payloadStart", js_bridge::wire::Schema::Num),
    ("payloadLength", js_bridge::wire::Schema::Num),
]));

/// `probeFrameHeader` over the binary wire.
#[napi(js_name = "probeFrameHeaderWire")]
pub fn probe_frame_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let buffer: serde_json::Value = js_bridge::wire::read_value(r, &S_PROBE_FRAME_HEADER_0)?;
        let offset: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &crate::port::probe_frame_header(buffer, offset)?;
        match out {
            Some(x0) => {
                w.tag(1);
                js_bridge::wire::write_value(w, x0, S_PROBE_FRAME_HEADER_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_DECODE_GROK_CREDITS_FRAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_DECODE_GROK_CREDITS_FRAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::OptJs(&js_bridge::wire::Schema::Obj(&[
    ("percentUsed", js_bridge::wire::Schema::Num),
    ("resetAt", js_bridge::wire::Schema::OptJs(&js_bridge::wire::Schema::Str16)),
]));

/// `decodeGrokCreditsFrame` over the binary wire.
#[napi(js_name = "decodeGrokCreditsFrameWire")]
pub fn decode_grok_credits_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let buffer: serde_json::Value = js_bridge::wire::read_value(r, &S_DECODE_GROK_CREDITS_FRAME_0)?;
        let out = &crate::port::decode_grok_credits_frame(buffer)?;
        match out {
            Some(x0) => {
                w.tag(1);
                js_bridge::wire::write_value(w, x0, S_DECODE_GROK_CREDITS_FRAME_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_FORMAT_KIMI_USAGE_ERROR_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_KIMI_USAGE_ERROR_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_KIMI_USAGE_ERROR_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatKimiUsageError` over the binary wire.
#[napi(js_name = "formatKimiUsageErrorWire")]
pub fn format_kimi_usage_error_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let status: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_KIMI_USAGE_ERROR_0)?;
        let response_text: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_KIMI_USAGE_ERROR_1)?;
        let out = &crate::port::format_kimi_usage_error(status, response_text)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_KIMI_USAGE_ERROR_OUT)?;
        Ok(())
    })
}

static S_U_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_U_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `U` over the binary wire.
#[napi(js_name = "UWire")]
pub fn u_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id: serde_json::Value = js_bridge::wire::read_value(r, &S_U_0)?;
        let out = &crate::port::u(id)?;
        js_bridge::wire::write_value(w, out, &S_U_OUT)?;
        Ok(())
    })
}

static S_TO_FINITE_NUMBER_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_FINITE_NUMBER_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toFiniteNumber` over the binary wire.
#[napi(js_name = "toFiniteNumberWire")]
pub fn to_finite_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_FINITE_NUMBER_0)?;
        let fallback: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &crate::port::to_finite_number(value, fallback)?;
        js_bridge::wire::write_value(w, out, &S_TO_FINITE_NUMBER_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_CLOUD_CODE_PROJECT_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_CLOUD_CODE_PROJECT_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeCloudCodeProjectId` over the binary wire.
#[napi(js_name = "normalizeCloudCodeProjectIdWire")]
pub fn normalize_cloud_code_project_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let project: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_CLOUD_CODE_PROJECT_ID_0)?;
        let out = &crate::port::normalize_cloud_code_project_id(project)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_CLOUD_CODE_PROJECT_ID_OUT)?;
        Ok(())
    })
}

static S_FORMAT_ZED_PLAN_LABEL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FORMAT_ZED_PLAN_LABEL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatZedPlanLabel` over the binary wire.
#[napi(js_name = "formatZedPlanLabelWire")]
pub fn format_zed_plan_label_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_plan: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_ZED_PLAN_LABEL_0)?;
        let out = &crate::port::format_zed_plan_label(raw_plan)?;
        js_bridge::wire::write_value(w, out, &S_FORMAT_ZED_PLAN_LABEL_OUT)?;
        Ok(())
    })
}

static S_PARSE_ZED_USAGE_LIMIT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_ZED_USAGE_LIMIT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseZedUsageLimit` over the binary wire.
#[napi(js_name = "parseZedUsageLimitWire")]
pub fn parse_zed_usage_limit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let limit: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_ZED_USAGE_LIMIT_0)?;
        let out = &crate::port::parse_zed_usage_limit(limit)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_ZED_USAGE_LIMIT_OUT)?;
        Ok(())
    })
}

static S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isZedTokenBillingModelRequestsLimit` over the binary wire.
#[napi(js_name = "isZedTokenBillingModelRequestsLimitWire")]
pub fn is_zed_token_billing_model_requests_limit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let limit_raw: serde_json::Value =
            js_bridge::wire::read_value(r, &S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_0)?;
        let out = &crate::port::is_zed_token_billing_model_requests_limit(limit_raw)?;
        js_bridge::wire::write_value(w, out, &S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_OUT)?;
        Ok(())
    })
}

static S_PARSE_ZED_AUTHENTICATED_USER_USAGE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_ZED_AUTHENTICATED_USER_USAGE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseZedAuthenticatedUserUsage` over the binary wire.
#[napi(js_name = "parseZedAuthenticatedUserUsageWire")]
pub fn parse_zed_authenticated_user_usage_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let user_info: serde_json::Value =
            js_bridge::wire::read_value(r, &S_PARSE_ZED_AUTHENTICATED_USER_USAGE_0)?;
        let out = &crate::port::parse_zed_authenticated_user_usage(user_info)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_ZED_AUTHENTICATED_USER_USAGE_OUT)?;
        Ok(())
    })
}
