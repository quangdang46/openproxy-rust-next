import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import {
  openaiToOpenAIResponsesResponse as origOpenaiToOpenAIResponsesResponse,
  openaiResponsesToOpenAIResponse as origOpenaiResponsesToOpenAIResponse,
} from "./.openai-responses.orig.js";
import { revive } from "../../../../../rust/openai-responses-response/revive.mjs";

const require = createRequire(import.meta.url);
const rustOpenaiResponses = require("../../../../../rust/openai-responses-response/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing stays wire-safe like wDyn. Map, Set, Date and typed arrays DO
// cross the JSON path (as $map/$set/$date/$bytes markers), so their contents
// are checked recursively — but NOT the binary wire, which rejects them and
// falls back to the JSON path inside index.cjs.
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

// `state` as an Array or Map/Set/Date instance is delegated to the
// original: JS arrays accept named props (started, responseId, msgItemAdded,
// funcCallIds, completedOutputItems, respToolChatIndex, …) that are
// invisible to JSON and cannot round-trip through the wire; Map/Set/Date
// states take expando props for the same reason. Map/Set VALUES inside
// state cross fine as markers.
const stateDelegated = (state) =>
  state === undefined ||
  Array.isArray(state) ||
  state instanceof Map ||
  state instanceof Set ||
  state instanceof Date;

// Copy the port's mutated state clone back onto the caller's object — the
// original mutates `state` in place.
const copyStateBack = (state, rs) => {
  if (rs && typeof rs === "object" && state && typeof state === "object") {
    for (const k of Object.keys(rs)) state[k] = rs[k];
  }
};

// openaiToOpenAIResponsesResponse / openaiResponsesToOpenAIResponse are
// ported to Rust (rust/openai-responses-response). Rust errors propagate —
// no fallback to the old JS logic. Both directions use the staged contract
// `(chunk, state[, entropy]) -> { response, state }`; direction B's
// `entropy.now` replaces every `Date.now()` (chatcmpl ids, `call_<ts>`
// fallback tool-call ids, created seconds). Direction A returns the events
// array directly; direction B returns a chat.completion.chunk or null.
//
// Results are run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$map": ...}` /
// `{"$set": ...}` / `{"$undefined": true}` markers (state.completedOutputItems
// / customToolNames / respToolChatIndex / respToolArgsEmitted are real
// Map/Set in JS) arrive as plain objects and must become real Map/Set/
// undefined again — the JSON path already revives.
export function openaiToOpenAIResponsesResponse(chunk, state) {
  if (!wireSafe(chunk) || stateDelegated(state) || !wireSafe(state)) {
    return origOpenaiToOpenAIResponsesResponse(chunk, state);
  }
  const r = rustOpenaiResponses.openaiToOpenAIResponsesResponse(chunk, state);
  if (r && typeof r === "object") {
    const rs = revive(r.state);
    const rr = revive(r.response);
    copyStateBack(state, rs);
    return rr;
  }
  return r;
}

export function openaiResponsesToOpenAIResponse(chunk, state) {
  if (!wireSafe(chunk) || stateDelegated(state) || !wireSafe(state)) {
    return origOpenaiResponsesToOpenAIResponse(chunk, state);
  }
  const r = rustOpenaiResponses.openaiResponsesToOpenAIResponse(chunk, state, {
    now: Date.now(),
  });
  if (r && typeof r === "object") {
    const rs = revive(r.state);
    const rr = revive(r.response);
    copyStateBack(state, rs);
    return rr;
  }
  return r;
}

// Register both directions
register(FORMATS.OPENAI, FORMATS.OPENAI_RESPONSES, null, openaiToOpenAIResponsesResponse);
register(FORMATS.OPENAI_RESPONSES, FORMATS.OPENAI, null, openaiResponsesToOpenAIResponse);
