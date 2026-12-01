import { ROLE, OPENAI_BLOCK, OPENAI_FINISH, DEFAULT_IMAGE_MIME } from "../schema/index.js";
import { buildChunk } from "../concerns/chunk.js";
import { toOpenAIUsage } from "../concerns/usage.js";
import { reasoningDelta } from "../concerns/reasoning.js";
import { encodeDataUri } from "../concerns/image.js";
import { toOpenAIFinish } from "../concerns/finishReason.js";
import { storeGeminiThoughtSignature } from "../../services/thoughtSignatureStore.js";
import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { geminiToOpenAIResponse as origGeminiToOpenAIResponse } from "./.gemini-to-openai.orig.js";

const require = createRequire(import.meta.url);
const rustGemini = require("../../../../../rust/gemini-to-openai/index.cjs");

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

// geminiToOpenAIResponse is ported to Rust (rust/gemini-to-openai). Rust
// errors propagate — no fallback to the old JS logic. The port uses the
// staged contract `(chunk, state, { now }) -> { response, state, effects }`:
// `now` replaces every `Date.now()` (chunkMeta created, msg_ id and
// functionCall ids), `effects` replays the fire-and-forget
// storeGeminiThoughtSignature calls, and the mutated `state` clone is copied
// back onto the caller's object (the original mutates in place).
//
// `state` as an Array is delegated to the original: JS arrays accept named
// props (`state.messageId = …`, `state.pendingThoughtSignature = …`) that
// are invisible to JSON and cannot round-trip through the wire. Map/Set/Date
// states take expando props for the same reason.
export function geminiToOpenAIResponse(chunk, state) {
  if (
    !wireSafe(chunk) ||
    state === undefined ||
    Array.isArray(state) ||
    state instanceof Map ||
    state instanceof Set ||
    state instanceof Date ||
    !wireSafe(state)
  ) {
    return origGeminiToOpenAIResponse(chunk, state);
  }
  const r = rustGemini.geminiToOpenAIResponse(chunk, state, {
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
  if (r && Array.isArray(r.effects)) {
    for (const e of r.effects) {
      storeGeminiThoughtSignature(e.callId, e.signature, e.sessionId, e.model);
    }
  }
  return r ? r.response : r;
}

// Register
register(FORMATS.GEMINI, FORMATS.OPENAI, null, geminiToOpenAIResponse);
register(FORMATS.GEMINI_CLI, FORMATS.OPENAI, null, geminiToOpenAIResponse);
register(FORMATS.ANTIGRAVITY, FORMATS.OPENAI, null, geminiToOpenAIResponse);
register(FORMATS.VERTEX, FORMATS.OPENAI, null, geminiToOpenAIResponse);
