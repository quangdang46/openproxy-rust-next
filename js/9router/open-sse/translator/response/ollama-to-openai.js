import { ROLE, OPENAI_BLOCK, OPENAI_FINISH } from "../schema/index.js";
import { buildChunk } from "../concerns/chunk.js";
import { toOpenAIUsage } from "../concerns/usage.js";
import { fallbackToolCallId } from "../concerns/toolCall.js";
import { toOpenAIFinish } from "../concerns/finishReason.js";
import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import {
  ollamaToOpenAIResponse as origOllamaToOpenAIResponse,
  ollamaBodyToOpenAI as origOllamaBodyToOpenAI,
} from "./.ollama-to-openai.orig.js";

const require = createRequire(import.meta.url);
const rustOllama = require("../../../../../rust/ollama-to-openai/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing stays wire-safe like wDyn. Map, Set, Date and typed arrays DO
// cross (as $map/$set/$date/$bytes markers), so their contents are checked
// recursively.
const wireSafe = (v, seen = new Set()) => {
  switch (typeof v) {
    case "undefined":
    case "boolean":
    case "number":
    case "string":
      return true;
    case "object": {
      if (v === null) return true;
      if (v instanceof Date) return true;
      if (ArrayBuffer.isView(v)) return true;
      if (seen.has(v)) return false;
      seen.add(v);
      let ok;
      if (v instanceof Map) {
        ok = [...v].every(([k, x]) => wireSafe(k, seen) && wireSafe(x, seen));
      } else if (v instanceof Set) {
        ok = [...v].every((x) => wireSafe(x, seen));
      } else if (Array.isArray(v)) {
        ok = v.every((x) => wireSafe(x, seen));
      } else {
        const p = Object.getPrototypeOf(v);
        ok =
          (p === Object.prototype || p === null) &&
          Object.keys(v).every((k) => wireSafe(v[k], seen));
      }
      seen.delete(v);
      return ok;
    }
    default:
      return false; // bigint, function, symbol
  }
};

// Both functions are ported to Rust (rust/ollama-to-openai). Rust errors
// propagate — no fallback to the old JS logic. The response function uses
// the staged contract `(chunk, state, { now }) -> { response, state }`:
// `now` replaces every `Date.now()` (chatcmpl- id, created seconds and
// fallback tool-call ids), and the mutated `state` clone is copied back
// onto the caller's object (the original mutates in place).
//
// `state` as an Array is delegated to the original: JS arrays accept named
// props (`state.ollama = …`, `state.accumulatedContent = …`) that are
// invisible to JSON and cannot round-trip through the wire.
export function ollamaToOpenAIResponse(chunk, state) {
  if (
    !wireSafe(chunk) ||
    state === undefined ||
    Array.isArray(state) ||
    // Map/Set/Date states take expando props in JS that can't cross the wire.
    state instanceof Map ||
    state instanceof Set ||
    state instanceof Date ||
    !wireSafe(state)
  ) {
    return origOllamaToOpenAIResponse(chunk, state);
  }
  const r = rustOllama.ollamaToOpenAIResponse(chunk, state, {
    now: Date.now(),
  });
  if (
    r &&
    typeof r === "object" &&
    r.state &&
    typeof r.state === "object" &&
    state &&
    typeof state === "object"
  ) {
    for (const k of Object.keys(r.state)) state[k] = r.state[k];
  }
  return r ? r.response : r;
}

export function ollamaBodyToOpenAI(body) {
  if (!wireSafe(body)) {
    return origOllamaBodyToOpenAI(body);
  }
  return rustOllama.ollamaBodyToOpenAI(body, { now: Date.now() });
}

// Register translator
register(FORMATS.OLLAMA, FORMATS.OPENAI, null, ollamaToOpenAIResponse);
