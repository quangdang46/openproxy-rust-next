/**
 * Tool normalization before dispatch:
 * - MCP-equivalent built-in tool dedup (Claude clients only, reduces token bloat).
 * - Exact same-name tool dedup for DeepSeek models — the DeepSeek upstream rejects
 *   duplicate tool names with 400 "Tool names must be unique" on every endpoint
 *   (verified live 2026-08-15 against api.deepseek.com, opencode.go and a LiteLLM
 *   gateway; GLM/MiniMax/Kimi upstreams accept duplicates). First definition wins,
 *   tool_choice and message-history references are by name/id so nothing breaks.
 * - tool_reference cleanup: history refs naming a stripped tool are replaced, so
 *   strict Claude-compatible upstreams don't reject the request.
 *
 * MIGRATED: business logic lives in Rust — rust/tool-deduper
 * (unit `open-sse/utils/toolDeduper.js`, export `dedupeTools`). N-API cannot
 * mutate `opts.messages`, so the port returns `edits` which are replayed here;
 * Rust errors surface as errors (no JS fallback).
 */
import deduperRust from "../../../../rust/tool-deduper/index.cjs";

const { dedupeToolsEdits } = deduperRust;

// The JSON-path export surfaces Rust errors as `Error` with a "TypeError: …"
// reason; restore the original exception type (same mapping as index.cjs).
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/;
const ERROR_CTORS = { TypeError, RangeError, SyntaxError, ReferenceError, URIError, EvalError };
function rustCall(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    const m = JS_ERRORS.exec(e?.message ?? "");
    if (m) throw new ERROR_CTORS[m[1]](m[2]);
    throw e;
  }
}

/**
 * @param {Array} tools - translated tools array
 * @param {Object} [opts]
 * @param {string|null} [opts.clientTool] - detected client ("claude" | "codex" | ...)
 * @param {string|null} [opts.model] - model id, may carry a (level) thinking suffix
 * @param {Array|null} [opts.messages] - translated messages; tool_reference blocks naming a stripped tool are replaced
 * @returns {{ tools: Array, stripped: Array<string> }}
 */
export function dedupeTools(tools, opts = {}) {
  // Early return mirrors the source: same `tools` reference, fresh `stripped`.
  // Also keeps non-JSON-serializable inputs on the JS side untouched.
  if (!Array.isArray(tools) || tools.length === 0) return { tools, stripped: [] };
  const res = rustCall(dedupeToolsEdits, tools, opts);
  if (res.stripped.length === 0) return { tools, stripped: res.stripped };
  const messages = opts?.messages;
  if (Array.isArray(messages)) {
    for (const e of res.edits) {
      const block = messages[e.msg]?.content?.[e.block];
      if (block) block.content = e.content;
    }
  }
  return { tools: res.tools, stripped: res.stripped };
}
