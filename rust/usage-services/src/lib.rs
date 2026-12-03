//! JS bindings for `open-sse/services/usage/`: generated from the signatures in `port.rs` by rust-anything.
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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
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
        let data = crate::js::from_json(&data)?;
        let out = port::parse_weekly_quota_summary(data)?;
        crate::js::to_json(&out)
    })
}

/// `fetchAntigravityWeeklyQuota`.
#[napi(js_name = "fetchAntigravityWeeklyQuota")]
pub async fn fetch_antigravity_weekly_quota(
    access_token: String,
    project_id: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let project_id = crate::js::from_json(&project_id)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out =
            port::fetch_antigravity_weekly_quota(access_token, project_id, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getClaudeUsage`.
#[napi(js_name = "getClaudeUsage")]
pub async fn get_claude_usage(
    access_token: String,
    proxy_options: String,
    options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let options = crate::js::from_json(&options)?;
        let out = port::get_claude_usage(access_token, proxy_options, options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `parseClaudeResetGrants`.
#[napi(js_name = "parseClaudeResetGrants")]
pub fn parse_claude_reset_grants(block: String) -> napi::Result<String> {
    run(move || {
        let block = crate::js::from_json(&block)?;
        let out = port::parse_claude_reset_grants(block)?;
        crate::js::to_json(&out)
    })
}

/// `consumeClaudeResetGrant`.
#[napi(js_name = "consumeClaudeResetGrant")]
pub async fn consume_claude_reset_grant(
    access_token: String,
    grant_id: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let grant_id = crate::js::from_json(&grant_id)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::consume_claude_reset_grant(access_token, grant_id, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getClinepassUsage`.
#[napi(js_name = "getClinepassUsage")]
pub async fn get_clinepass_usage(
    access_token: Option<String>,
    api_key: Option<String>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_clinepass_usage(access_token, api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCodeBuddyCnUsage`.
#[napi(js_name = "getCodeBuddyCnUsage")]
pub async fn get_code_buddy_cn_usage(
    access_token: String,
    api_key: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let api_key = crate::js::from_json(&api_key)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_code_buddy_cn_usage(
            access_token,
            api_key,
            provider_specific_data,
            proxy_options,
        )
        .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCodeBuddyIntlUsage`.
#[napi(js_name = "getCodeBuddyIntlUsage")]
pub async fn get_code_buddy_intl_usage(
    access_token: String,
    api_key: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let api_key = crate::js::from_json(&api_key)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_code_buddy_intl_usage(
            access_token,
            api_key,
            provider_specific_data,
            proxy_options,
        )
        .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCodexUsage`.
#[napi(js_name = "getCodexUsage")]
pub async fn get_codex_usage(access_token: String, proxy_options: String) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_codex_usage(access_token, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCodexRateLimitResetCredits`.
#[napi(js_name = "getCodexRateLimitResetCredits")]
pub async fn get_codex_rate_limit_reset_credits(
    access_token: String,
    proxy_options: String,
    provider_specific_data: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let out = port::get_codex_rate_limit_reset_credits(
            access_token,
            proxy_options,
            provider_specific_data,
        )
        .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `consumeCodexRateLimitResetCredit`.
#[napi(js_name = "consumeCodexRateLimitResetCredit")]
pub async fn consume_codex_rate_limit_reset_credit(
    access_token: String,
    redeem_request_id: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let redeem_request_id = crate::js::from_json(&redeem_request_id)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::consume_codex_rate_limit_reset_credit(
            access_token,
            redeem_request_id,
            proxy_options,
        )
        .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCommandCodeUsage`.
#[napi(js_name = "getCommandCodeUsage")]
pub async fn get_command_code_usage(
    api_key: Option<String>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_command_code_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getCursorUsage`.
#[napi(js_name = "getCursorUsage")]
pub async fn get_cursor_usage(
    access_token: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out =
            port::get_cursor_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getDeepseekUsage`.
#[napi(js_name = "getDeepseekUsage")]
pub async fn get_deepseek_usage(
    api_key: Option<String>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_deepseek_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getGitHubUsage`.
#[napi(js_name = "getGitHubUsage")]
pub async fn get_git_hub_usage(
    access_token: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out =
            port::get_git_hub_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `parseGlmQuotaResponse`.
#[napi(js_name = "parseGlmQuotaResponse")]
pub fn parse_glm_quota_response(json: String) -> napi::Result<String> {
    run(move || {
        let json = crate::js::from_json(&json)?;
        let out = port::parse_glm_quota_response(json)?;
        crate::js::to_json(&out)
    })
}

/// `getGlmUsage`.
#[napi(js_name = "getGlmUsage")]
pub async fn get_glm_usage(
    api_key: String,
    provider: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let provider = crate::js::from_json(&provider)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_glm_usage(api_key, provider, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getGeminiUsage`.
#[napi(js_name = "getGeminiUsage")]
pub async fn get_gemini_usage(
    access_token: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out =
            port::get_gemini_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `parseGrokCliBilling`.
#[napi(js_name = "parseGrokCliBilling")]
pub fn parse_grok_cli_billing(billing: String, user: String) -> napi::Result<String> {
    run(move || {
        let billing = crate::js::from_json(&billing)?;
        let user = crate::js::from_json(&user)?;
        let out = port::parse_grok_cli_billing(billing, user)?;
        crate::js::to_json(&out)
    })
}

/// `fetchGrokCliCreditsConfig`.
#[napi(js_name = "fetchGrokCliCreditsConfig")]
pub async fn fetch_grok_cli_credits_config(
    access_token: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::fetch_grok_cli_credits_config(access_token, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getGrokCliUsage`.
#[napi(js_name = "getGrokCliUsage")]
pub async fn get_grok_cli_usage(
    access_token: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out =
            port::get_grok_cli_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `probeFrameHeader`.
#[napi(js_name = "probeFrameHeader")]
pub fn probe_frame_header(buffer: String, offset: Option<f64>) -> napi::Result<String> {
    run(move || {
        let buffer = crate::js::from_json(&buffer)?;
        let out = port::probe_frame_header(buffer, offset)?;
        crate::js::to_json(&out)
    })
}

/// `decodeGrokCreditsFrame`.
#[napi(js_name = "decodeGrokCreditsFrame")]
pub fn decode_grok_credits_frame(buffer: String) -> napi::Result<String> {
    run(move || {
        let buffer = crate::js::from_json(&buffer)?;
        let out = port::decode_grok_credits_frame(buffer)?;
        crate::js::to_json(&out)
    })
}

/// `getGroqUsage`.
#[napi(js_name = "getGroqUsage")]
pub async fn get_groq_usage(
    api_key: Option<String>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_groq_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `formatKimiUsageError`.
#[napi(js_name = "formatKimiUsageError")]
pub fn format_kimi_usage_error(status: String, response_text: String) -> napi::Result<String> {
    run(move || {
        let status = crate::js::from_json(&status)?;
        let response_text = crate::js::from_json(&response_text)?;
        let out = port::format_kimi_usage_error(status, response_text)?;
        crate::js::to_json(&out)
    })
}

/// `getKimiUsage`.
#[napi(js_name = "getKimiUsage")]
pub async fn get_kimi_usage(
    access_token: Option<String>,
    api_key: Option<String>,
    proxy_options: String,
    provider_specific_data: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let out =
            port::get_kimi_usage(access_token, api_key, proxy_options, provider_specific_data)
                .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getKiroUsage`.
#[napi(js_name = "getKiroUsage")]
pub async fn get_kiro_usage(
    access_token: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_kiro_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getMiniMaxUsage`.
#[napi(js_name = "getMiniMaxUsage")]
pub async fn get_mini_max_usage(
    api_key: String,
    provider: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let provider = crate::js::from_json(&provider)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_mini_max_usage(api_key, provider, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getIflowUsage`.
#[napi(js_name = "getIflowUsage")]
pub async fn get_iflow_usage(access_token: String) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let out = port::get_iflow_usage(access_token).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getOllamaUsage`.
#[napi(js_name = "getOllamaUsage")]
pub async fn get_ollama_usage(
    api_key: String,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_ollama_usage(api_key, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getVercelAiGatewayUsage`.
#[napi(js_name = "getVercelAiGatewayUsage")]
pub async fn get_vercel_ai_gateway_usage(
    api_key: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_vercel_ai_gateway_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getQoderUsage`.
#[napi(js_name = "getQoderUsage")]
pub async fn get_qoder_usage(
    access_token: String,
    proxy_options: String,
    provider_id: Option<String>,
) -> napi::Result<String> {
    run_async(async move {
        let access_token = crate::js::from_json(&access_token)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_qoder_usage(access_token, proxy_options, provider_id).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getOpenCodeGoUsage`.
#[napi(js_name = "getOpenCodeGoUsage")]
pub async fn get_open_code_go_usage(
    api_key: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_open_code_go_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getOpenCodeZenUsage`.
#[napi(js_name = "getOpenCodeZenUsage")]
pub async fn get_open_code_zen_usage(
    api_key: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let api_key = crate::js::from_json(&api_key)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_open_code_zen_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `U`.
#[napi(js_name = "U")]
pub fn u(id: String) -> napi::Result<String> {
    run(move || {
        let id = crate::js::from_json(&id)?;
        let out = port::u(id)?;
        crate::js::to_json(&out)
    })
}

/// `toFiniteNumber`.
#[napi(js_name = "toFiniteNumber")]
pub fn to_finite_number(value: String, fallback: Option<f64>) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::to_finite_number(value, fallback)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeCloudCodeProjectId`.
#[napi(js_name = "normalizeCloudCodeProjectId")]
pub fn normalize_cloud_code_project_id(project: String) -> napi::Result<String> {
    run(move || {
        let project = crate::js::from_json(&project)?;
        let out = port::normalize_cloud_code_project_id(project)?;
        crate::js::to_json(&out)
    })
}

/// `fetchWithTimeout`.
#[napi(js_name = "fetchWithTimeout")]
pub async fn fetch_with_timeout(
    url: String,
    opts: String,
    ms: Option<f64>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let url = crate::js::from_json(&url)?;
        let opts = crate::js::from_json(&opts)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::fetch_with_timeout(url, opts, ms, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getSyntheticUsage`.
#[napi(js_name = "getSyntheticUsage")]
pub async fn get_synthetic_usage(
    api_key: Option<String>,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_synthetic_usage(api_key, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getXiaomiMimoUsage`.
#[napi(js_name = "getXiaomiMimoUsage")]
pub async fn get_xiaomi_mimo_usage(
    access_token: Option<String>,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_xiaomi_mimo_usage(access_token, provider_specific_data, proxy_options)
            .await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `formatZedPlanLabel`.
#[napi(js_name = "formatZedPlanLabel")]
pub fn format_zed_plan_label(raw_plan: String) -> napi::Result<String> {
    run(move || {
        let raw_plan = crate::js::from_json(&raw_plan)?;
        let out = port::format_zed_plan_label(raw_plan)?;
        crate::js::to_json(&out)
    })
}

/// `parseZedUsageLimit`.
#[napi(js_name = "parseZedUsageLimit")]
pub fn parse_zed_usage_limit(limit: String) -> napi::Result<String> {
    run(move || {
        let limit = crate::js::from_json(&limit)?;
        let out = port::parse_zed_usage_limit(limit)?;
        crate::js::to_json(&out)
    })
}

/// `isZedTokenBillingModelRequestsLimit`.
#[napi(js_name = "isZedTokenBillingModelRequestsLimit")]
pub fn is_zed_token_billing_model_requests_limit(limit_raw: String) -> napi::Result<String> {
    run(move || {
        let limit_raw = crate::js::from_json(&limit_raw)?;
        let out = port::is_zed_token_billing_model_requests_limit(limit_raw)?;
        crate::js::to_json(&out)
    })
}

/// `parseZedAuthenticatedUserUsage`.
#[napi(js_name = "parseZedAuthenticatedUserUsage")]
pub fn parse_zed_authenticated_user_usage(user_info: String) -> napi::Result<String> {
    run(move || {
        let user_info = crate::js::from_json(&user_info)?;
        let out = port::parse_zed_authenticated_user_usage(user_info)?;
        crate::js::to_json(&out)
    })
}

/// `getZedUsage`.
#[napi(js_name = "getZedUsage")]
pub async fn get_zed_usage(
    access_token: Option<String>,
    provider_specific_data: String,
    proxy_options: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let proxy_options = crate::js::from_json(&proxy_options)?;
        let out = port::get_zed_usage(access_token, provider_specific_data, proxy_options).await?;
        crate::js::to_json(&out)
    })
    .await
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

static S_PARSE_WEEKLY_QUOTA_SUMMARY_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseWeeklyQuotaSummary` over the binary wire.
#[napi(js_name = "parseWeeklyQuotaSummaryWire")]
pub fn parse_weekly_quota_summary_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::parse_weekly_quota_summary(data)?;
        wire::write_value(w, out, &S_PARSE_WEEKLY_QUOTA_SUMMARY_OUT)?;
        Ok(())
    })
}

static S_PARSE_CLAUDE_RESET_GRANTS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_CLAUDE_RESET_GRANTS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseClaudeResetGrants` over the binary wire.
#[napi(js_name = "parseClaudeResetGrantsWire")]
pub fn parse_claude_reset_grants_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let block: serde_json::Value = wire::read_value(r, &S_PARSE_CLAUDE_RESET_GRANTS_0)?;
        let out = &port::parse_claude_reset_grants(block)?;
        wire::write_value(w, out, &S_PARSE_CLAUDE_RESET_GRANTS_OUT)?;
        Ok(())
    })
}

static S_PARSE_GLM_QUOTA_RESPONSE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_GLM_QUOTA_RESPONSE_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseGlmQuotaResponse` over the binary wire.
#[napi(js_name = "parseGlmQuotaResponseWire")]
pub fn parse_glm_quota_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let json: serde_json::Value = wire::read_value(r, &S_PARSE_GLM_QUOTA_RESPONSE_0)?;
        let out = &port::parse_glm_quota_response(json)?;
        wire::write_value(w, out, &S_PARSE_GLM_QUOTA_RESPONSE_OUT)?;
        Ok(())
    })
}

static S_PARSE_GROK_CLI_BILLING_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_GROK_CLI_BILLING_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseGrokCliBilling` over the binary wire.
#[napi(js_name = "parseGrokCliBillingWire")]
pub fn parse_grok_cli_billing_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let billing: serde_json::Value = wire::read_value(r, &S_PARSE_GROK_CLI_BILLING_0)?;
        let user: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::parse_grok_cli_billing(billing, user)?;
        wire::write_value(w, out, &S_PARSE_GROK_CLI_BILLING_OUT)?;
        Ok(())
    })
}

static S_PROBE_FRAME_HEADER_0: wire::Schema = wire::Schema::Dyn;
static S_PROBE_FRAME_HEADER_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("flag", wire::Schema::Num),
    ("payloadStart", wire::Schema::Num),
    ("payloadLength", wire::Schema::Num),
]));

/// `probeFrameHeader` over the binary wire.
#[napi(js_name = "probeFrameHeaderWire")]
pub fn probe_frame_header_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let buffer: serde_json::Value = wire::read_value(r, &S_PROBE_FRAME_HEADER_0)?;
        let offset: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::probe_frame_header(buffer, offset)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_PROBE_FRAME_HEADER_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_DECODE_GROK_CREDITS_FRAME_0: wire::Schema = wire::Schema::Dyn;
static S_DECODE_GROK_CREDITS_FRAME_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("percentUsed", wire::Schema::Num),
    ("resetAt", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `decodeGrokCreditsFrame` over the binary wire.
#[napi(js_name = "decodeGrokCreditsFrameWire")]
pub fn decode_grok_credits_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let buffer: serde_json::Value = wire::read_value(r, &S_DECODE_GROK_CREDITS_FRAME_0)?;
        let out = &port::decode_grok_credits_frame(buffer)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_DECODE_GROK_CREDITS_FRAME_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_FORMAT_KIMI_USAGE_ERROR_0: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_KIMI_USAGE_ERROR_1: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_KIMI_USAGE_ERROR_OUT: wire::Schema = wire::Schema::Dyn;

/// `formatKimiUsageError` over the binary wire.
#[napi(js_name = "formatKimiUsageErrorWire")]
pub fn format_kimi_usage_error_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let status: serde_json::Value = wire::read_value(r, &S_FORMAT_KIMI_USAGE_ERROR_0)?;
        let response_text: serde_json::Value = wire::read_value(r, &S_FORMAT_KIMI_USAGE_ERROR_1)?;
        let out = &port::format_kimi_usage_error(status, response_text)?;
        wire::write_value(w, out, &S_FORMAT_KIMI_USAGE_ERROR_OUT)?;
        Ok(())
    })
}

static S_U_0: wire::Schema = wire::Schema::Dyn;
static S_U_OUT: wire::Schema = wire::Schema::Dyn;

/// `U` over the binary wire.
#[napi(js_name = "UWire")]
pub fn u_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id: serde_json::Value = wire::read_value(r, &S_U_0)?;
        let out = &port::u(id)?;
        wire::write_value(w, out, &S_U_OUT)?;
        Ok(())
    })
}

static S_TO_FINITE_NUMBER_0: wire::Schema = wire::Schema::Dyn;
static S_TO_FINITE_NUMBER_OUT: wire::Schema = wire::Schema::Dyn;

/// `toFiniteNumber` over the binary wire.
#[napi(js_name = "toFiniteNumberWire")]
pub fn to_finite_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_TO_FINITE_NUMBER_0)?;
        let fallback: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::to_finite_number(value, fallback)?;
        wire::write_value(w, out, &S_TO_FINITE_NUMBER_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_CLOUD_CODE_PROJECT_ID_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_CLOUD_CODE_PROJECT_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeCloudCodeProjectId` over the binary wire.
#[napi(js_name = "normalizeCloudCodeProjectIdWire")]
pub fn normalize_cloud_code_project_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let project: serde_json::Value = wire::read_value(r, &S_NORMALIZE_CLOUD_CODE_PROJECT_ID_0)?;
        let out = &port::normalize_cloud_code_project_id(project)?;
        wire::write_value(w, out, &S_NORMALIZE_CLOUD_CODE_PROJECT_ID_OUT)?;
        Ok(())
    })
}

static S_FORMAT_ZED_PLAN_LABEL_0: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_ZED_PLAN_LABEL_OUT: wire::Schema = wire::Schema::Dyn;

/// `formatZedPlanLabel` over the binary wire.
#[napi(js_name = "formatZedPlanLabelWire")]
pub fn format_zed_plan_label_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_plan: serde_json::Value = wire::read_value(r, &S_FORMAT_ZED_PLAN_LABEL_0)?;
        let out = &port::format_zed_plan_label(raw_plan)?;
        wire::write_value(w, out, &S_FORMAT_ZED_PLAN_LABEL_OUT)?;
        Ok(())
    })
}

static S_PARSE_ZED_USAGE_LIMIT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_ZED_USAGE_LIMIT_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseZedUsageLimit` over the binary wire.
#[napi(js_name = "parseZedUsageLimitWire")]
pub fn parse_zed_usage_limit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let limit: serde_json::Value = wire::read_value(r, &S_PARSE_ZED_USAGE_LIMIT_0)?;
        let out = &port::parse_zed_usage_limit(limit)?;
        wire::write_value(w, out, &S_PARSE_ZED_USAGE_LIMIT_OUT)?;
        Ok(())
    })
}

static S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_OUT: wire::Schema = wire::Schema::Dyn;

/// `isZedTokenBillingModelRequestsLimit` over the binary wire.
#[napi(js_name = "isZedTokenBillingModelRequestsLimitWire")]
pub fn is_zed_token_billing_model_requests_limit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let limit_raw: serde_json::Value =
            wire::read_value(r, &S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_0)?;
        let out = &port::is_zed_token_billing_model_requests_limit(limit_raw)?;
        wire::write_value(w, out, &S_IS_ZED_TOKEN_BILLING_MODEL_REQUESTS_LIMIT_OUT)?;
        Ok(())
    })
}

static S_PARSE_ZED_AUTHENTICATED_USER_USAGE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_ZED_AUTHENTICATED_USER_USAGE_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseZedAuthenticatedUserUsage` over the binary wire.
#[napi(js_name = "parseZedAuthenticatedUserUsageWire")]
pub fn parse_zed_authenticated_user_usage_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let user_info: serde_json::Value =
            wire::read_value(r, &S_PARSE_ZED_AUTHENTICATED_USER_USAGE_0)?;
        let out = &port::parse_zed_authenticated_user_usage(user_info)?;
        wire::write_value(w, out, &S_PARSE_ZED_AUTHENTICATED_USER_USAGE_OUT)?;
        Ok(())
    })
}
