/**
 * Kiro-specific constants and helpers.
 *
 * Mirrors the behaviour of `internal/translator/kiro/common/constants.go` and
 * `internal/translator/kiro/claude/kiro_claude_request.go` from the
 * CLIProxyAPIPlus reference implementation, scoped down to what 9router needs:
 *
 *   - `-agentic` model suffix detection + chunked-write system prompt
 *   - reasoning / thinking trigger detection (Anthropic-Beta header,
 *     Claude `thinking`, OpenAI `reasoning_effort`, AMP/Cursor magic tag)
 *   - schema-specific native effort fields for supported GPT and Claude models
 *   - legacy `<thinking_mode>` system-prompt injection for other models
 *
 * Kiro upstream does not advertise `-agentic` model IDs; they are a 9router
 * fiction. The suffix is stripped before the request leaves this process.
 */

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOpenSseConfig = require("../../../../rust/open-sse-config/index.cjs");

export const KIRO_AGENTIC_SUFFIX = "-agentic";
export const KIRO_THINKING_SUFFIX = "-thinking";
export const KIRO_TOOL_NAME_MAX_LENGTH = 64;
export const KIRO_TOOL_DESCRIPTION_MAX_LENGTH = 10237;
export const KIRO_TOOL_ID_MAX_LENGTH = 64;
export const KIRO_CODEWHISPERER_TARGET =
  "AmazonCodeWhispererStreamingService.GenerateAssistantResponse";
export const KIRO_ENDPOINT_FALLBACK_STATUSES = new Set([401, 403, 404]);

// Public default CodeWhisperer profile ARNs (us-east-1), keyed by auth method.
// Used when an account cannot resolve its own profileArn. Builder ID and social
// (Google/GitHub) sign-ins map to different shared profiles.
export const KIRO_DEFAULT_PROFILE_ARNS = {
  "builder-id": "arn:aws:codewhisperer:us-east-1:638616132270:profile/AAAACCCCXXXX",
  social: "arn:aws:codewhisperer:us-east-1:699475941385:profile/EHGA3GRVQMUK",
};

// Back-compat single default (Builder ID).
export const KIRO_DEFAULT_PROFILE_ARN = KIRO_DEFAULT_PROFILE_ARNS["builder-id"];

/** Resolve the shared default profileArn for a given auth method. */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveDefaultProfileArn(authMethod) {
  return rustOpenSseConfig.resolveDefaultProfileArn(authMethod);
}

export const KIRO_THINKING_BUDGET_DEFAULT = 16000;

/**
 * Anthropic date-suffixed snapshot id, e.g. `claude-sonnet-4-5-20250929`.
 * Kiro's data plane only accepts the dotted alias (`claude-sonnet-4.5`).
 */
const ANTHROPIC_SNAPSHOT_SUFFIX = /-\d{8}$/;

/**
 * Fold an Anthropic model id onto the Kiro upstream alias.
 *
 * Anthropic and Kiro disagree on id spelling: Anthropic ships
 * `claude-sonnet-4-5-20250929` / `claude-opus-4-5`, while Kiro's
 * `GenerateAssistantResponse` only accepts `claude-sonnet-4.5` and answers
 * anything else with `400 INVALID_MODEL_ID`.
 *
 * Clients that speak the Anthropic Messages API (Claude Code, cc-switch, …)
 * send the Anthropic spelling, so the raw id has to be folded onto the Kiro
 * alias before the request leaves this process. Matching is keyword-based
 * rather than an exact-id table: snapshot suffixes and future minor revisions
 * would otherwise fall through and 400 upstream.
 *
 * Unknown ids are returned untouched so operators can still pass through
 * models Kiro adds ahead of this list.
 *
 * @param {string} model
 * @returns {string}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function normalizeKiroUpstreamModelId(model) {
  // Original JS returned non-string inputs untouched; the Rust port takes
  // `String`, so preserve the passthrough here in the shim.
  if (typeof model !== "string") return model;
  return rustOpenSseConfig.normalizeKiroUpstreamModelId(model);
}

/**
 * Resolve a Kiro model after consuming the generic model(level) suffix.
 * The suffix is a 9router request override, not part of Kiro's upstream model id.
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveKiroModelIntent(model) {
  return rustOpenSseConfig.resolveKiroModelIntent(model);
}

/** Apply a parsed model(level) override without mutating the caller's body. */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function applyKiroThinkingOverride(body, override) {
  return rustOpenSseConfig.applyKiroThinkingOverride(body, override);
}

export const KIRO_AGENTIC_SYSTEM_PROMPT = `
# CRITICAL: CHUNKED WRITE PROTOCOL (MANDATORY)

You MUST follow these rules for ALL file operations. Violation causes server timeouts and task failure.

## ABSOLUTE LIMITS
- **MAXIMUM 350 LINES** per single write/edit operation - NO EXCEPTIONS
- **RECOMMENDED 300 LINES** or less for optimal performance
- **NEVER** write entire files in one operation if >300 lines

## MANDATORY CHUNKED WRITE STRATEGY

### For NEW FILES (>300 lines total):
1. FIRST: Write initial chunk (first 250-300 lines) using write_to_file/fsWrite
2. THEN: Append remaining content in 250-300 line chunks using file append operations
3. REPEAT: Continue appending until complete

### For EDITING EXISTING FILES:
1. Use surgical edits (apply_diff/targeted edits) - change ONLY what's needed
2. NEVER rewrite entire files - use incremental modifications
3. Split large refactors into multiple small, focused edits

### For LARGE CODE GENERATION:
1. Generate in logical sections (imports, types, functions separately)
2. Write each section as a separate operation
3. Use append operations for subsequent sections

## EXAMPLES OF CORRECT BEHAVIOR

CORRECT: Writing a 600-line file
- Operation 1: Write lines 1-300 (initial file creation)
- Operation 2: Append lines 301-600

CORRECT: Editing multiple functions
- Operation 1: Edit function A
- Operation 2: Edit function B
- Operation 3: Edit function C

WRONG: Writing 500 lines in single operation -> TIMEOUT
WRONG: Rewriting entire file to change 5 lines -> TIMEOUT
WRONG: Generating massive code blocks without chunking -> TIMEOUT

## WHY THIS MATTERS
- Server has 2-3 minute timeout for operations
- Large writes exceed timeout and FAIL completely
- Chunked writes are FASTER and more RELIABLE
- Failed writes waste time and require retry

REMEMBER: When in doubt, write LESS per operation. Multiple small operations > one large operation.
`.trim();

/**
 * Resolve the Kiro thinking budget requested by a client.
 *
 * Reuses the shared thinkingUnified parser (extractThinking) so every client
 * shape (Claude output_config.effort / thinking.budget_tokens, OpenAI
 * reasoning_effort / reasoning.effort, Gemini, Qwen) maps consistently. Explicit
 * `none`/`off`/disabled wins and returns null (no prefix injected).
 * buildThinkingSystemPrefix performs Kiro's final 1..32000 clamp.
 *
 * @param {object} body OpenAI/Claude-shaped request body
 * @param {object} [headers] Original inbound HTTP headers (case-insensitive)
 * @param {string} [model] Model id the caller asked for
 * @returns {number|null} budget to inject, or null when thinking is disabled
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveKiroThinkingBudget(body, headers, model) {
  return rustOpenSseConfig.resolveKiroThinkingBudget(body, headers, model);
}

function parseClaudeVersion(model) {
  if (typeof model !== "string") return null;
  const normalized = model.toLowerCase().replace(/-/g, ".");
  const match = normalized.match(/(?:^|[/.])claude(?:[/.][a-z]+)*[/.](\d+)(?:[/.](\d+))?(?:[/.]|$)/);
  if (!match) return null;
  return { major: Number(match[1]), minor: match[2] === undefined ? null : Number(match[2]) };
}

// Kiro effort tiers per model (kiro.dev docs + live additionalModelRequestFieldsSchema):
// 4.6 Claude models cap at low|medium|high|max; 4.7+ add xhigh. Unknown models stay conservative.
function kiroModelLacksXhigh(model) {
  const v = parseClaudeVersion(model);
  return !v || (v.major === 4 && v.minor !== null && v.minor <= 6);
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function extractKiroEffortLevel(body, model) {
  return rustOpenSseConfig.extractKiroEffortLevel(body, model);
}

function extractKiroGptEffortLevel(body) {
  const effort =
    body?.output_config?.effort ??
    body?.reasoning_effort ??
    (typeof body?.reasoning === "object" ? body.reasoning?.effort : null);
  if (typeof effort !== "string") return null;
  const normalized = effort.toLowerCase();
  if (normalized === "max") return "xhigh";
  // Kiro CLI does not advertise an explicit GPT "none" wire value; omit it.
  if (["low", "medium", "high", "xhigh"].includes(normalized)) {
    return normalized;
  }
  return null;
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function buildKiroAdditionalModelRequestFields(body, effortPath = "output_config", model) {
  return rustOpenSseConfig.buildKiroAdditionalModelRequestFields(body, effortPath, model);
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveKiroEffortPath(model) {
  return rustOpenSseConfig.resolveKiroEffortPath(model);
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function supportsKiroAdditionalModelRequestFields(model) {
  return rustOpenSseConfig.supportsKiroAdditionalModelRequestFields(model);
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function usesKiroNativeGptEffort(body, model) {
  return rustOpenSseConfig.usesKiroNativeGptEffort(body, model);
}

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function buildKiroAdditionalModelRequestFieldsForModel(body, model) {
  return rustOpenSseConfig.buildKiroAdditionalModelRequestFieldsForModel(body, model);
}

/**
 * Detect whether an inbound request is asking for reasoning / thinking output.
 * Thin wrapper over resolveKiroThinkingBudget (single source of truth).
 *
 * @param {object} body OpenAI-shaped request body (post-translation)
 * @param {object} [headers] Original inbound HTTP headers (case-insensitive)
 * @param {string} [model] Model id the caller asked for (post-strip ok)
 * @returns {boolean}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function isThinkingEnabled(body, headers, model) {
  return rustOpenSseConfig.isThinkingEnabled(body, headers, model);
}

/**
 * Detect whether a model id refers to a 9router synthetic agentic variant.
 * Agentic variants share the same upstream model as the base; the only
 * difference is the chunked-write system prompt this module injects.
 *
 * @param {string} model
 * @returns {boolean}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
// Guard: the bridge only carries strings for this export — JS returns false for non-strings.
export function isAgenticModel(model) {
  if (typeof model !== "string") return false;
  return rustOpenSseConfig.isAgenticModel(model);
}

/**
 * Strip the `-agentic` suffix from a model id, leaving the upstream-real id.
 *
 * @param {string} model
 * @returns {string}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
// Guard: the bridge only carries strings for this export — JS returns non-string input untouched.
export function stripAgenticSuffix(model) {
  if (typeof model !== "string") return model;
  return rustOpenSseConfig.stripAgenticSuffix(model);
}

/**
 * Detect whether a model id is a 9router synthetic thinking variant
 * (e.g. `claude-sonnet-4.5-thinking`). Same upstream model as the base; the
 * only difference is `<thinking_mode>enabled</thinking_mode>` injection.
 *
 * Note: real Kiro thinking-capable variants exist (e.g. `kimi-k2-thinking` in
 * other providers), but for the `kr/` namespace there is no `-thinking`
 * model on Kiro upstream. Treat the suffix as a synthetic alias.
 *
 * @param {string} model Model id with `-agentic` already stripped
 * @returns {boolean}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
// Guard: the bridge only carries strings for this export — JS returns false for non-strings.
export function isThinkingModel(model) {
  if (typeof model !== "string") return false;
  return rustOpenSseConfig.isThinkingModel(model);
}

/**
 * Strip the `-thinking` suffix from a model id.
 *
 * @param {string} model
 * @returns {string}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
// Guard: the bridge only carries strings for this export — JS returns non-string input untouched.
export function stripThinkingSuffix(model) {
  if (typeof model !== "string") return model;
  return rustOpenSseConfig.stripThinkingSuffix(model);
}

/**
 * Resolve a 9router model id to the real upstream Kiro model id, plus flags
 * describing which behaviours the suffixes implied.
 *
 *   resolveKiroModel("claude-sonnet-4.5-thinking-agentic")
 *     => { upstream: "claude-sonnet-4.5", agentic: true, thinking: true }
 *   resolveKiroModel("claude-sonnet-4.5-thinking")
 *     => { upstream: "claude-sonnet-4.5", agentic: false, thinking: true }
 *   resolveKiroModel("claude-sonnet-4.5-agentic")
 *     => { upstream: "claude-sonnet-4.5", agentic: true, thinking: false }
 *   resolveKiroModel("claude-sonnet-4.5")
 *     => { upstream: "claude-sonnet-4.5", agentic: false, thinking: false }
 *
 * @param {string} model
 * @returns {{ upstream: string, agentic: boolean, thinking: boolean }}
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
// Guard: the bridge only carries strings for this export — JS resolves non-strings to { upstream: model, agentic: false, thinking: false }.
export function resolveKiroModel(model) {
  if (typeof model !== "string") return { upstream: model, agentic: false, thinking: false };
  return rustOpenSseConfig.resolveKiroModel(model);
}

/**
 * Build the magic system-prompt prefix that turns Kiro reasoning on.
 * Same shape as CLIProxyAPIPlus.
 *
 * @param {number} [budget=KIRO_THINKING_BUDGET_DEFAULT]
 */
// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function buildThinkingSystemPrefix(budget = KIRO_THINKING_BUDGET_DEFAULT) {
  return rustOpenSseConfig.buildThinkingSystemPrefix(budget);
}

function pickHeader(headers, name) {
  if (!headers) return undefined;
  if (typeof headers.get === "function") {
    return headers.get(name);
  }
  const lower = name.toLowerCase();
  for (const key of Object.keys(headers)) {
    if (key.toLowerCase() === lower) {
      return headers[key];
    }
  }
  return undefined;
}

function containsThinkingModeTag(body) {
  const messages = Array.isArray(body?.messages) ? body.messages : [];
  for (const msg of messages) {
    if (!msg) continue;
    if (msg.role !== "system" && msg.role !== "user") continue;
    const content = msg.content;
    if (typeof content === "string") {
      if (containsTagInText(content)) return true;
    } else if (Array.isArray(content)) {
      for (const part of content) {
        const text = part?.text;
        if (typeof text === "string" && containsTagInText(text)) return true;
      }
    }
  }
  if (typeof body?.system === "string" && containsTagInText(body.system)) return true;
  return false;
}

function containsTagInText(text) {
  if (!text) return false;
  if (!text.includes("<thinking_mode>")) return false;
  return text.includes("<thinking_mode>enabled</thinking_mode>")
    || text.includes("<thinking_mode>interleaved</thinking_mode>");
}
