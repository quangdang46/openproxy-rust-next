// DeepSeek-web-specific tool-call translation — Rust-backed adapter.
//
// The parsing/serialization engine lives in rust/deepseekwebtools-rs
// (ported from the original deepseekWebTools.js; pristine copy kept at
// .deepseekWebTools.orig.js). This wrapper keeps the JS-only pieces that
// cannot cross the N-API wire:
//   - getToolNonce (WeakMap identity + Math.random) → passed as `nonce`
//   - parseFullWidthDsmlCalls / extractFullWidthDsmlArgs (Ajv schema
//     validation via deepseekWebToolBinding) → computed here and passed as
//     the `forkDsml` staged input
//   - finalizeBoundCalls / finalizeParsedToolCalls (nonce + Ajv checks)
//     applied to the staged result
// See rust/deepseekwebtools-rs/PORT-NOTES.md for the staged contract.

import { createRequire } from "node:module";

import {
  getRequestedToolNames,
  getToolNonce,
  parseToolCallsFromText,
  resolveRequestedToolName,
  stripRanges,
} from "./webTools.js";
import {
  asRecord,
  finalizeBoundCalls,
  finalizeParsedToolCalls,
  validateToolArguments,
} from "./deepseekWebToolBinding.js";

const require = createRequire(import.meta.url);
const rustDeepSeekWebTools = require("../../../../rust/deepseekwebtools-rs/index.cjs");

export {
  hasMalformedDeepSeekToolIntent,
  hasMalformedDeepSeekToolMarkup,
} from "./deepseekWebToolBinding.js";

// ── JS-only helpers retained from the original module ───────────────────────

function parseJsonOrNull(raw) {
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

/** Parse a full-width-DSML invoke body's `<parameter>` children, falling back to bare JSON. */
function extractFullWidthDsmlArgs(body) {
  const args = {};
  const paramRe =
    /<(?:｜｜DSML｜｜|\|DSML\|)\s*parameter\s+name=["']([^"']+)["'][^>]*>([\s\S]*?)(?:<\/?(?:｜｜DSML｜｜|\|DSML\|)\s*parameter\s*>|(?=<(?:｜｜DSML｜｜|\|DSML\|)\s*parameter\s+name=|<\/(?:｜｜DSML｜｜|\|DSML\|)\s*invoke\s*>))/g;
  let param = null;
  while ((param = paramRe.exec(body)) !== null) {
    const raw = param[2].trim();
    args[param[1]] = parseJsonOrNull(raw) ?? raw;
  }
  if (Object.keys(args).length > 0) return args;

  const parsed = parseJsonOrNull(body.trim() || "{}");
  if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) Object.assign(args, parsed);
  return args;
}

function parseFullWidthDsmlCalls(text, idSeed, requestedTools) {
  const marker = /<(?:(?:｜｜DSML｜｜)|(?:\|DSML\|))/;
  if (!marker.test(text)) return { content: text, toolCalls: null, recognized: false };

  const requested = getRequestedToolNames(requestedTools);
  const nonce = getToolNonce(requestedTools);
  const calls = [];
  const ranges = [];
  const invokeRe =
    /<(?<dsml>｜｜DSML｜｜|\|DSML\|)\s*invoke\s+name=["']([^"']+)["']\s*>([\s\S]*?)<\/\k<dsml>\s*invoke\s*>/g;
  let match = null;
  let sawInvokeTag = false;
  let rejectedInvoke = false;
  while ((match = invokeRe.exec(text)) !== null) {
    sawInvokeTag = true;
    const resolvedName = resolveRequestedToolName(match[2], requested);
    if (!nonce || !resolvedName) {
      rejectedInvoke = true;
      continue;
    }
    const parsedArgs = extractFullWidthDsmlArgs(match[3]);
    const nestedArgs = asRecord(parsedArgs.arguments);
    const emittedNonce = parsedArgs._nonce ?? nestedArgs?._nonce;
    if (emittedNonce !== nonce) {
      rejectedInvoke = true;
      continue;
    }
    let args;
    if (nestedArgs) {
      const { _nonce: _boundNonce, ...rest } = nestedArgs;
      args = rest;
    } else {
      const { _nonce: _boundNonce, name: _redundantName, ...rest } = parsedArgs;
      args = rest;
    }
    if (!validateToolArguments(requestedTools, resolvedName, args)) {
      rejectedInvoke = true;
      continue;
    }
    calls.push({
      id: `${idSeed}_${calls.length}`,
      type: "function",
      function: { name: resolvedName, arguments: JSON.stringify(args) },
    });
    ranges.push({ start: match.index, end: invokeRe.lastIndex });
  }

  if (rejectedInvoke || calls.length === 0) {
    return { content: text, toolCalls: null, recognized: sawInvokeTag };
  }

  const callsEnvelope = /<\/?(?:｜｜DSML｜｜|\|DSML\|)\s*calls\s*>/g;
  let envelope = null;
  while ((envelope = callsEnvelope.exec(text)) !== null) {
    ranges.push({ start: envelope.index, end: callsEnvelope.lastIndex });
  }
  return { content: stripRanges(text, ranges), toolCalls: calls, recognized: true };
}

// ── Public exports (Rust-backed) ─────────────────────────────────────────────

export function serializeDeepSeekToolPrompt(tools) {
  return rustDeepSeekWebTools.serializeDeepSeekToolPrompt(tools, {
    nonce: getToolNonce(tools),
  });
}

export function buildToolConversationPrompt(messages, toolSystemPrompt) {
  return rustDeepSeekWebTools.buildToolConversationPrompt(messages, toolSystemPrompt);
}

export function parseDeepSeekToolCalls(text, idSeed = "call", requestedTools) {
  const seed = idSeed === undefined ? "call" : idSeed;
  // The original strips the trailing provider disclaimer up front; the Rust
  // port does the same internally, but forkDsml (computed in JS on the
  // original text) must see the already-stripped text to match.
  const strippedText =
    typeof text === "string"
      ? text.replace(/\s*This response is AI-generated, for reference only\.\s*$/i, "")
      : text;
  const forkDsml = parseFullWidthDsmlCalls(strippedText, seed, requestedTools);
  const staged = rustDeepSeekWebTools.parseDeepSeekToolCalls(
    strippedText,
    seed,
    requestedTools,
    { nonce: getToolNonce(requestedTools) },
    forkDsml
  );
  const rawText = staged.rawText;
  switch (staged.stage) {
    case "canonical":
      return finalizeParsedToolCalls(
        rawText,
        parseToolCallsFromText(rawText, seed, requestedTools),
        requestedTools
      );
    case "bound":
      return finalizeBoundCalls(
        rawText,
        { content: staged.content, toolCalls: staged.toolCalls },
        requestedTools
      );
    case "parsed":
      return finalizeParsedToolCalls(
        rawText,
        {
          content: staged.content,
          toolCalls: staged.toolCalls,
          ...(staged.recognized !== undefined ? { recognized: staged.recognized } : {}),
        },
        requestedTools
      );
    default:
      // "none" — invalid input or tags present but nothing parsed.
      return { content: staged.content, toolCalls: null };
  }
}
