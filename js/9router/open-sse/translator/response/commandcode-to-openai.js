import { ROLE, OPENAI_BLOCK, OPENAI_FINISH } from "../schema/index.js";
import { buildChunk } from "../concerns/chunk.js";
import { toOpenAIUsage } from "../concerns/usage.js";
import { reasoningDelta } from "../concerns/reasoning.js";
import { fallbackToolCallId } from "../concerns/toolCall.js";
import { toOpenAIFinish } from "../concerns/finishReason.js";
import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { commandCodeToOpenAIResponse as origCommandCodeToOpenAIResponse } from "./.commandcode-to-openai.orig.js";
import { revive } from "../../../../../rust/commandcode-to-openai/revive.mjs";

const require = createRequire(import.meta.url);
const rustCommandCode = require("../../../../../rust/commandcode-to-openai/index.cjs");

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

// commandCodeToOpenAIResponse is ported to Rust (rust/commandcode-to-openai).
// Rust errors propagate — no fallback to the old JS logic. The port uses the
// staged contract `(chunk, state, { now }) -> { response, state }`:
// `now` replaces every `Date.now()` (ensureState chatcmpl id + created
// seconds, fallbackToolCallId timestamp), and the mutated `state` clone is
// copied back onto the caller's object (the original mutates in place).
//
// The result is run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$map": ...}` /
// `{"$set": ...}` / `{"$undefined": true}` markers (state.toolIndexById,
// state.openTools, sparse tool_calls indexes) arrive as plain objects and
// must become real Map/Set/undefined again — the JSON path already revives.
//
// `state` as an Array is delegated to the original: JS arrays accept named
// props (responseId, toolIndexById, …) that are invisible to JSON and cannot
// round-trip through the wire. Map/Set/Date states take expando props for
// the same reason.
export function commandCodeToOpenAIResponse(chunk, state) {
  if (
    !wireSafe(chunk) ||
    state === undefined ||
    Array.isArray(state) ||
    state instanceof Map ||
    state instanceof Set ||
    state instanceof Date ||
    !wireSafe(state)
  ) {
    return origCommandCodeToOpenAIResponse(chunk, state);
  }
  const r = rustCommandCode.commandCodeToOpenAIResponse(chunk, state, {
    now: Date.now(),
  });
  if (r && typeof r === "object") {
    const rs = revive(r.state);
    const rr = revive(r.response);
    if (
      rs &&
      typeof rs === "object" &&
      state &&
      typeof state === "object"
    ) {
      for (const k of Object.keys(rs)) state[k] = rs[k];
    }
    return rr;
  }
  return r;
}

register(FORMATS.COMMANDCODE, FORMATS.OPENAI, null, commandCodeToOpenAIResponse);
