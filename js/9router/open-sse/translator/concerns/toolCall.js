// Tool call helper functions for translator
//
// Ported to Rust (rust/translator-concerns): generateToolCallId,
// getToolCallIds, hasToolResults, defaultClaudeToolType,
// shouldDefaultClaudeToolType, fallbackToolCallId, ensureToolCallIds,
// fixMissingToolResponses. The mutating helpers replay `edits`/`items`
// returned by the port (N-API cannot mutate the caller's body).

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

const { ensureToolCallIdsEdits, fixMissingToolResponsesEdits } = rustConcerns;

// The JSON-path exports surface Rust errors as `Error` with a "TypeError: …"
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
// `ensureToolCallIdsEdits` reports mid-mutation throws as `{ edits, error }`
// data (partial edits must be replayed first, like the JS source).
function rustDataError(text) {
  const m = JS_ERRORS.exec(text ?? "");
  if (m) throw new ERROR_CTORS[m[1]](m[2]);
  throw new Error(text);
}
function replayEdits(body, edits) {
  for (const e of edits) {
    let o = body;
    for (let k = 0; k < e.path.length - 1; k++) o = o[e.path[k]];
    o[e.path[e.path.length - 1]] = e.value;
  }
}

// Fallback streaming tool_call id when provider omits one (index optional)
export function fallbackToolCallId(...args) {
  return rustConcerns.fallbackToolCallId(...args);
}

// Generate deterministic tool call ID from position + tool name (cache-friendly)
export function generateToolCallId(...args) {
  return rustConcerns.generateToolCallId(...args);
}

// Ensure all tool_calls have valid id field and arguments is string (some providers require it)
export function ensureToolCallIds(body) {
  const res = rustCall(ensureToolCallIdsEdits, body);
  replayEdits(body, res.edits);
  if (res.error) rustDataError(res.error);
  return body;
}

// Get tool_call ids from assistant message (OpenAI format: tool_calls, Claude format: tool_use in content)
export function getToolCallIds(...args) {
  return rustConcerns.getToolCallIds(...args);
}

// Check if user message has tool_result for given ids (OpenAI format: role=tool, Claude format: tool_result in content)
export function hasToolResults(...args) {
  return rustConcerns.hasToolResults(...args);
}

// Fix missing tool responses - insert empty tool_result if assistant has tool_use but next message has no tool_result
export function fixMissingToolResponses(body) {
  const res = rustCall(fixMissingToolResponsesEdits, body);
  if (Array.isArray(res.items)) {
    const orig = body.messages;
    body.messages = res.items.map((it) =>
      it !== null && typeof it === "object" && "$ref" in it ? orig[it.$ref] : it
    );
  }
  return body;
}

// Default `type: "custom"` on Claude-format tools that arrive without one.
// Anthropic's Claude tool schema requires `type` to be explicitly set; strict gateways
// (e.g., MiniMax Anthropic-compatible endpoint, error 2013) reject legacy payloads that
// omit it with HTTP 400. Tools that already carry a truthy `type` (e.g., `computer_use`,
// `bash`, `web_search_20250305`) are passed through untouched.
//
// Spread order matters: `{ ...tool, type: "custom" }` (spread first, override last)
// ensures that falsy `type` values (null, undefined, "") in the original tool don't
// overwrite the default. `{ type: "custom", ...tool }` would let `type: null` survive.
export function defaultClaudeToolType(...args) {
  return rustConcerns.defaultClaudeToolType(...args);
}

// Whether Claude-format tools need explicit `type` defaulting before dispatch.
// Only gateways that declare the `requireClaudeToolType` quirk (MiniMax) reject typeless
// tools. Applying the default globally breaks Claude-format endpoints that only accept the
// legacy typeless tool shape — DeepSeek's Anthropic-compatible endpoint answers HTTP 400
// "unknown variant `custom`" and every Claude Code request routed there fails (#3905).
export function shouldDefaultClaudeToolType(...args) {
  return rustConcerns.shouldDefaultClaudeToolType(...args);
}
