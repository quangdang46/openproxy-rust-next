/**
 * Cursor to OpenAI Response Translator
 * CursorExecutor already emits OpenAI format - this is a passthrough
 *
 * cursorToOpenAIResponse is ported to Rust (rust/cursor-resp, crate
 * cursor-resp). Rust errors propagate — no fallback to the old JS logic.
 * The binary wire cannot carry values JSON has no shape for — functions,
 * symbols, BigInt, circular references, or class instances; those rare
 * arguments delegate to the preserved original at
 * ./.cursor-to-openai.orig.js (also the parity oracle).
 */
import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { cursorToOpenAIResponse as origCursorToOpenAIResponse } from "./.cursor-to-openai.orig.js";

const require = createRequire(import.meta.url);
const rustCursor = require("../../../../../rust/cursor-resp/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing (same object twice, no cycle) stays wire-safe like wDyn.
const wireSafe = (v, seen = new Set()) => {
  switch (typeof v) {
    case "undefined":
    case "boolean":
    case "number":
    case "string":
      return true;
    case "object": {
      if (v === null) return true;
      if (seen.has(v)) return false;
      seen.add(v);
      let ok;
      if (Array.isArray(v)) {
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

/**
 * Convert Cursor response to OpenAI format
 * Since CursorExecutor.transformProtobufToSSE/JSON already emits OpenAI chunks,
 * this is a passthrough translator (similar to Kiro pattern)
 */
export function cursorToOpenAIResponse(chunk, state) {
  if (!wireSafe(chunk) || (state !== undefined && !wireSafe(state))) {
    return origCursorToOpenAIResponse(chunk, state);
  }
  return rustCursor.cursorToOpenAIResponse(chunk, state);
}

register(FORMATS.CURSOR, FORMATS.OPENAI, null, cursorToOpenAIResponse);
