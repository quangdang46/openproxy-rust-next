import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { GEMINI_ROLE, OPENAI_FINISH, GEMINI_FINISH } from "../schema/index.js";
import { extractReasoningText } from "../concerns/reasoning.js";
import { createRequire } from "node:module";
import { openaiToAntigravityResponse as origOpenaiToAntigravityResponse } from "./.openai-to-antigravity.orig.js";

const require = createRequire(import.meta.url);
const rustAntigravity = require("../../../../../rust/openai-to-antigravity/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing (same object twice, no cycle) stays wire-safe like wDyn. Map, Set,
// Date and typed arrays DO cross (as $map/$set/$date/$bytes markers), so
// their contents are checked recursively.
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

// openaiToAntigravityResponse is ported to Rust (rust/openai-to-antigravity,
// crate openai-to-antigravity). Rust errors propagate — no fallback to the
// old JS logic. The port uses the staged contract
// `(chunk, state, { now }) -> { response, state }`: `now` replaces the single
// `Date.now()` fallback id, and the mutated `state` clone is copied back
// onto the caller's object (the original mutates in place).
//
// `state` as an Array is delegated to the original: JS arrays accept named
// props (`state._toolCallAccum = …`) that are invisible to JSON and cannot
// round-trip through the wire.
export function openaiToAntigravityResponse(chunk, state) {
  if (
    !wireSafe(chunk) ||
    state === undefined ||
    Array.isArray(state) ||
    !wireSafe(state)
  ) {
    return origOpenaiToAntigravityResponse(chunk, state);
  }
  const r = rustAntigravity.openaiToAntigravityResponse(chunk, state, {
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

// Register translator
register(FORMATS.OPENAI, FORMATS.ANTIGRAVITY, null, openaiToAntigravityResponse);
