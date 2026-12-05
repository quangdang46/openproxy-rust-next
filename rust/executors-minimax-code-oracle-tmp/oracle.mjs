// Deterministic oracle for open-sse/executors/minimax-code.js.
//
// The file exports `normalizeQuotaResponse` (async, consumes a fetch
// Response — not bridge-serializable) and `MinimaxCodeExecutor` (IO class).
// The pure decision core is staged here as `classifyQuotaResponse(status,
// text)`, reproducing every branch of normalizeQuotaResponse verbatim
// (minus the Response/Headers assembly, which stays js_only):
//   - status not in {402,403,429}            → { kind: "input" }
//   - status 429 or body fails QUOTA_RE      → { kind: "passthrough", status }
//   - 402/403 + QUOTA_RE                      → { kind: "rate-limit", ... }
// `text` is what `await response.text()` produced; RegExp.test/trim/JSON.parse
// keep their native coercion/throw behavior.
//
// js_only: the Response/Headers assembly itself, MinimaxCodeExecutor,
// lease/refresh token paths.

const QUOTA_RE = /insufficient|balance|credit|quota|exhaust|limit|余额|积分|额度|不足|用完|上限/i;

export function classifyQuotaResponse(status, text) {
  if (status !== 402 && status !== 403 && status !== 429) {
    return { kind: "input" };
  }
  if (status === 429 || !QUOTA_RE.test(text)) {
    return { kind: "passthrough", status };
  }

  let msg = text.trim();
  try {
    const v = JSON.parse(text);
    msg = v?.error?.message ?? v?.message ?? v?.msg ?? v?.base_resp?.status_msg ?? msg;
  } catch { /* keep raw text */ }
  const body = JSON.stringify({
    type: "error",
    error: { type: "rate_limit_error", message: `usage limit reached: ${msg}` },
  });
  return { kind: "rate-limit", status: 429, statusText: "Too Many Requests", body };
}
