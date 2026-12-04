// Deterministic oracle for open-sse/executors/deepseek-web.js — staged copy of
// the remaining pure module-scope helpers not already covered by
// `rust/executors-deepseek_web` (extractUserToken, messagesToPrompt) or the
// `deepseek-web`/`deepseek-stream-format` crates. Self-contained, no deps.
//
// js_only (not in this oracle): evictOldest (Map mutation), errorResponse
// (Response object), generateFakeCookie / solvePow (randomness/crypto),
// transformSSE / collectSSEContent (async stream transforms),
// acquireAccessToken / createSession / deleteSessionOnDeepSeek /
// getPowChallenge (network), buildToolAwareOpenAIResult (stream assembly),
// DeepSeekWebExecutor class.

function resolveModelOptions(model, bodyObj) {
  const m = (model || "").toLowerCase();
  const modelType = m.includes("pro") || m.includes("expert") ? "expert" : "default";
  const thinkingEnabled =
    m.includes("r1") ||
    m.includes("think") ||
    m.includes("reason") ||
    bodyObj?.thinking_enabled === true ||
    bodyObj?.thinking === true ||
    !!bodyObj?.reasoning_effort;
  const searchEnabled =
    m.includes("search") ||
    bodyObj?.search_enabled === true ||
    bodyObj?.search === true ||
    bodyObj?.web_search === true;
  return { modelType, thinkingEnabled, searchEnabled };
}

function parseDeepSeekErrorPayload(payload) {
  if (!payload || typeof payload !== "object") return null;
  const code = typeof payload.code === "number" ? payload.code : undefined;
  const msg = payload.msg;
  const bizMsg = payload.data?.biz_msg;
  const messageRaw = typeof msg === "string" ? msg : typeof bizMsg === "string" ? bizMsg : "";
  if (code !== undefined && code !== 0) {
    return { code, message: messageRaw || `DeepSeek error ${code}` };
  }
  return null;
}

export { resolveModelOptions, parseDeepSeekErrorPayload };
