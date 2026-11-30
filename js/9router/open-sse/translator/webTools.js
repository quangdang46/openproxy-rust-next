// Tool-call translation for web-cookie providers (DeepSeek Web, Perplexity Web, etc.).
//
// All nine pure exports are ported to Rust (rust/web-tools, crate webtools-rs):
// tool-name resolution, loose-JSON parsing, range stripping, prompt
// serialization, `<tool>`/`<tool_call>`/DSML parsing, and the tool-aware
// request/response helpers. Rust errors propagate — no fallback to the old
// JS logic.
//
// `getToolNonce` stays in JS: it keys a per-request nonce on the tools[]
// array identity via WeakMap plus Math.random — neither crosses the JSON
// wire. The wrapper resolves the nonce (and Date.now for buildToolAwareResult)
// and passes them to Rust as a trailing `entropy` argument, exactly matching
// what the original computed internally.
//
// The original source is preserved at ./.webTools.orig.js (parity oracle
// together with rust/web-tools/oracle.mjs, which pins the nondeterminism
// sources for recording).

import { createRequire } from "node:module";
import { getToolNonce } from "./.webTools.orig.js";

const require = createRequire(import.meta.url);
const rustWebTools = require("../../../../rust/web-tools/index.cjs");

export { getToolNonce };

// Trailing entropy arg consumed by the Rust port: the nonce the original
// derived from the same tools[] reference, plus the epoch-ms timestamp
// buildToolAwareResult used for its `${idSeed}-${Date.now()}` seed.
const entropyFor = (tools) => ({ nonce: getToolNonce(tools), now: Date.now() });

export function getRequestedToolNames(tools) {
  return rustWebTools.getRequestedToolNames(tools);
}

export function resolveRequestedToolName(emitted, requestedTools) {
  return rustWebTools.resolveRequestedToolName(emitted, requestedTools);
}

export function parseLooseJsonObject(raw) {
  return rustWebTools.parseLooseJsonObject(raw);
}

export function stripRanges(text, ranges) {
  return rustWebTools.stripRanges(text, ranges);
}

export function toArgumentsString(value) {
  return rustWebTools.toArgumentsString(value);
}

/**
 * Serialize an OpenAI `tools` array into a system-prompt block that instructs the
 * web UI model how to invoke a tool (emit a `<tool>{...}</tool>` block). Returns an
 * empty string when there are no usable tools.
 */
export function serializeToolsToPrompt(tools) {
  return rustWebTools.serializeToolsToPrompt(tools, entropyFor(tools));
}

/**
 * Parse `<tool>{...}</tool>` or `<tool_call>{...}</tool_call>` blocks out of
 * upstream text into OpenAI `tool_calls`.
 */
export function parseToolCallsFromText(text, idSeed = "call", requestedTools) {
  return rustWebTools.parseToolCallsFromText(
    text,
    idSeed,
    requestedTools,
    entropyFor(requestedTools)
  );
}

/**
 * Extract tools from an OpenAI request body and inject the tool contract when
 * tools are present.
 */
export function prepareToolMessages(bodyObj, messages) {
  return rustWebTools.prepareToolMessages(
    bodyObj,
    messages,
    entropyFor(bodyObj?.tools)
  );
}

/**
 * Parse tool calls from a model's text response. Returns the cleaned content
 * (with `<tool>` blocks stripped), the parsed tool calls (or null), and the
 * appropriate finish_reason.
 */
export function buildToolAwareResult(rawContent, requestedTools, idSeed = "call") {
  return rustWebTools.buildToolAwareResult(
    rawContent,
    requestedTools,
    idSeed,
    entropyFor(requestedTools)
  );
}
