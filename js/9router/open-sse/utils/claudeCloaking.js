import { createHash, randomBytes, randomUUID } from "crypto";
import { createRequire } from "node:module";
import "../providers/shared.js";
import { getClaudeCliVersion } from "./claudeCliVersion.js";

// The four pure sync exports are ported to Rust (rust/claude-cloaking):
// extractClaudeSessionIdFromUserId, cloakClaudeTools, decloakToolNames,
// decloakStreamChunk. `applyCloaking` and its private helpers stay JS-side —
// they need randomBytes/randomUUID/sha256 and the billing-header version.
const require = createRequire(import.meta.url);
const rustCC = require("../../../../rust/claude-cloaking/index.cjs");

const CC_ENTRYPOINT = "sdk-cli";

// Generate the billing header expected from current Claude Code clients.
// x-anthropic-billing-header: cc_version=<ver>.<build>; cc_entrypoint=sdk-cli; cch=<hash>;
function generateBillingHeader(payload) {
  const content = JSON.stringify(payload);
  const cch = createHash("sha256").update(content).digest("hex").slice(0, 5);
  const buildHash = randomBytes(2).toString("hex").slice(0, 3);
  return `x-anthropic-billing-header: cc_version=${getClaudeCliVersion()}.${buildHash}; cc_entrypoint=${CC_ENTRYPOINT}; cch=${cch};`;
}

// Derive a deterministic UUID-v4-shaped string from a seed (stable per account)
function deriveUuid(seed) {
  const h = createHash("sha256").update(seed).digest("hex");
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-4${h.slice(13, 16)}-${((parseInt(h[16], 16) & 0x3) | 0x8).toString(16)}${h.slice(17, 20)}-${h.slice(20, 32)}`;
}

// Generate fake user ID in the current Claude Code JSON format:
// {"device_id":"<64hex>","account_uuid":"<uuid>","session_id":"<uuid>"}
// device_id/account_uuid derive from apiKey (stable per account), session_id per-conversation
function generateFakeUserID(sessionId, apiKey) {
  const deviceId = apiKey ? createHash("sha256").update(`device:${apiKey}`).digest("hex") : randomBytes(32).toString("hex");
  const accountUuid = apiKey ? deriveUuid(`account:${apiKey}`) : randomUUID();
  const cleanSessionId = typeof sessionId === "string" ? sessionId.replace(/^claude:/i, "").trim() : null;
  const sessionUuid = cleanSessionId || randomUUID();
  return `{"device_id":"${deviceId}","account_uuid":"${accountUuid}","session_id":"${sessionUuid}"}`;
}

// The port reports V8-style "TypeError: …" reasons; restore the class.
function callRust(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    if (typeof e?.message === "string" && e.message.startsWith("TypeError:")) {
      throw new TypeError(e.message.slice("TypeError: ".length));
    }
    throw e;
  }
}

export function extractClaudeSessionIdFromUserId(userId) {
  return callRust(rustCC.extractClaudeSessionIdFromUserId, userId);
}

/**
 * Cloak tools before sending to Claude provider (anti-ban):
 * - Rename client tools with the CLAUDE_TOOL_SUFFIX ("_ide") in tools[] and messages[]
 * - Skip tools that carry a `type` (server-side built-ins) — sent as-is
 * - Inject CC_DECOY_TOOLS after client tools
 * Returns { body, toolNameMap } where toolNameMap maps suffixed → original
 * @param {object} body - Claude API request body
 * @returns {{ body: object, toolNameMap: Map|null }}
 */
export function cloakClaudeTools(body) {
  const r = callRust(rustCC.cloakClaudeTools, body);
  // Rust signals identity passthrough with a sentinel; restore the same ref.
  if (r.body === rustCC.PASSTHROUGH) r.body = body;
  return r;
}

// Decloak tool_use names in non-streaming Claude response body (INPUT side)
export function decloakToolNames(body, toolNameMap) {
  const r = callRust(rustCC.decloakToolNames, body, toolNameMap);
  return r === rustCC.PASSTHROUGH ? body : r;
}

/**
 * Decloak the tool name inside a single streamed Claude SSE event.
 *
 * Streaming counterpart of decloakToolNames(). Required for claude→claude
 * proxying: translateResponse() returns same-format chunks untouched, so
 * without this the client receives the cloaked ("_ide"-suffixed) tool name
 * and rejects the call as an unknown tool. In a Claude SSE stream a tool
 * name appears exactly once per call — on the content_block_start event of
 * a tool_use block; argument deltas carry no name.
 *
 * Falls back to stripping the literal CLAUDE_TOOL_SUFFIX when the name isn't
 * in toolNameMap (map lost across a retry/reconnect), matching the
 * non-streaming decloak behavior. Decoy tool names (real CC tool names) and
 * anything else pass through unchanged.
 *
 * @param {object|null} chunk - Parsed SSE event (may be null on stream flush)
 * @param {Map|null} toolNameMap - Suffixed → original name map from cloakClaudeTools()
 * @returns {object|null} The chunk, with the tool_use name restored when cloaked
 */
export function decloakStreamChunk(chunk, toolNameMap) {
  const r = callRust(rustCC.decloakStreamChunk, chunk, toolNameMap);
  return r === rustCC.PASSTHROUGH ? chunk : r;
}

/**
 * Apply Claude cloaking to request body:
 * 1. Inject billing header as first system block
 * 2. Inject fake user ID into metadata (JSON format, session_id aligned with X-Claude-Code-Session-Id)
 * Only applies when using OAuth token (sk-ant-oat).
 * @param {object} body - Claude API request body
 * @param {string} apiKey - API key or OAuth token
 * @param {string} [sessionId] - Session ID to align with X-Claude-Code-Session-Id header
 * @returns {object} Modified body
 */
export function applyCloaking(body, apiKey, sessionId) {
  if (!apiKey || !apiKey.includes("sk-ant-oat")) return body;

  const result = { ...body };

  // Inject billing header as system[0], preserve existing system blocks
  const billingText = generateBillingHeader(body);
  const billingBlock = { type: "text", text: billingText };

  if (Array.isArray(result.system)) {
    // Skip if already injected
    if (!result.system[0]?.text?.startsWith("x-anthropic-billing-header:")) {
      result.system = [billingBlock, ...result.system];
    }
  } else if (typeof result.system === "string") {
    result.system = [billingBlock, { type: "text", text: result.system }];
  } else {
    result.system = [billingBlock];
  }

  // Inject fake user ID into metadata (session_id must match X-Claude-Code-Session-Id)
  const existingUserId = result.metadata?.user_id;
  if (!existingUserId) {
    result.metadata = { ...result.metadata, user_id: generateFakeUserID(sessionId, apiKey) };
  }

  return result;
}
