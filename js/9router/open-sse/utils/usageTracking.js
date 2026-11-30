/**
 * Token Usage Tracking - Extract, normalize, estimate and log token usage
 *
 * The eleven pure helpers are ported to Rust (rust/usage-tracking); COLORS,
 * DEBUG_USAGE and logUsage stay JS (env-bound / console I/O). Rust errors
 * propagate — no fallback to the old JS logic.
 */

import { createRequire } from "node:module";
import { FORMATS } from "../translator/formats.js";
const require = createRequire(import.meta.url);
const rustUsageTracking = require("../../../../rust/usage-tracking/index.cjs");

// Legacy per-chunk usage console line; off by default (superseded by "📊 done")
const DEBUG_USAGE = process.env.LOG_USAGE_VERBOSE === "1";

// ANSI color codes
export const COLORS = {
  reset: "\x1b[0m",
  red: "\x1b[31m",
  green: "\x1b[32m",
  yellow: "\x1b[33m",
  blue: "\x1b[34m",
  cyan: "\x1b[36m"
};

// Get HH:MM:SS timestamp
function getTimeString() {
  return new Date().toLocaleTimeString("en-US", { hour12: false, hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

/**
 * Add buffer tokens to usage to prevent context errors
 * @param {object} usage - Usage object (any format)
 * @returns {object} Usage with buffer added
 */
export function addBufferToUsage(usage) {
  return rustUsageTracking.addBufferToUsage(usage);
}

export function filterUsageForFormat(usage, targetFormat) {
  return rustUsageTracking.filterUsageForFormat(usage, targetFormat);
}

export function normalizeUsage(usage) {
  return rustUsageTracking.normalizeUsage(usage);
}

export function canonicalizeUsage(usage) {
  return rustUsageTracking.canonicalizeUsage(usage);
}

export function hasValidUsage(usage) {
  return rustUsageTracking.hasValidUsage(usage);
}

export function extractUsage(chunk) {
  return rustUsageTracking.extractUsage(chunk);
}

export function mergeUsage(prev, next) {
  return rustUsageTracking.mergeUsage(prev, next);
}

export function estimateInputTokens(body) {
  return rustUsageTracking.estimateInputTokens(body);
}

export function estimateOutputTokens(contentLength) {
  return rustUsageTracking.estimateOutputTokens(contentLength);
}

// `formatUsage`/`estimateUsage` only branch on `targetFormat === FORMATS.CLAUDE`;
// every other value yields the OpenAI shape. The N-API wrapper rejects lone
// surrogates, which can never equal a FORMATS constant anyway, so coerce them
// (and non-strings) to OPENAI to preserve the original's fall-through.
function normalizeTargetFormat(targetFormat) {
  return typeof targetFormat === "string" && targetFormat.isWellFormed()
    ? targetFormat
    : FORMATS.OPENAI;
}

export function formatUsage(inputTokens, outputTokens, targetFormat) {
  return rustUsageTracking.formatUsage(
    inputTokens,
    outputTokens,
    normalizeTargetFormat(targetFormat)
  );
}

export function estimateUsage(body, contentLength, targetFormat = FORMATS.OPENAI) {
  return rustUsageTracking.estimateUsage(
    body,
    contentLength,
    normalizeTargetFormat(targetFormat)
  );
}

/**
 * Log usage with cache info (green color)
 */
export function logUsage(provider, usage, model = null, connectionId = null, apiKey = null) {
  if (!usage || typeof usage !== "object") return;

  // Console output moved to the unified "📊 done" line (streamingHandler). Kept as
  // a no-op hook so callers stay unchanged; usage persistence happens via saveUsageStats.
  if (!DEBUG_USAGE) return;

  const p = provider?.toUpperCase() || "UNKNOWN";

  // Support both formats:
  // - OpenAI: prompt_tokens, completion_tokens
  // - Claude: input_tokens, output_tokens
  const inTokens = usage?.prompt_tokens || usage?.input_tokens || 0;
  const outTokens = usage?.completion_tokens || usage?.output_tokens || 0;
  const accountPrefix = connectionId ? connectionId.slice(0, 8) + "..." : "unknown";

  let msg = `[${getTimeString()}] 📊 ${COLORS.green}[USAGE] ${p} | in=${inTokens} | out=${outTokens} | account=${accountPrefix}${COLORS.reset}`;

  // Add estimated flag if present
  if (usage.estimated) {
    msg += ` ${COLORS.yellow}(estimated)${COLORS.reset}`;
  }

  // Add cache info if present (unified from different formats)
  const cacheRead = usage.cache_read_input_tokens || usage.cached_tokens || usage.prompt_tokens_details?.cached_tokens;
  if (cacheRead) msg += ` | cache_read=${cacheRead}`;

  const cacheCreation = usage.cache_creation_input_tokens;
  if (cacheCreation) msg += ` | cache_create=${cacheCreation}`;

  const reasoning = usage.reasoning_tokens;
  if (reasoning) msg += ` | reasoning=${reasoning}`;

  console.log(msg);
}
