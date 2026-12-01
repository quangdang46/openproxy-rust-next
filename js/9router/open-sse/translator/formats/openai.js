// OpenAI format helpers, ported to Rust (rust/openai-format, crate
// openai-format). Rust errors propagate — no fallback to the old JS logic.
//
// The binary wire cannot carry values JSON has no shape for — BigInt,
// functions, symbols, class instances (Date/Map/Uint8Array), or circular
// references. For those rare arguments the call delegates to the preserved
// original at ./.openai.orig.js (which is also the parity oracle together
// with rust/openai-format/parity-manual.mjs); everything else runs in Rust.

import { createRequire } from "node:module";
import * as origOpenai from "./.openai.orig.js";
import {
  VALID_OPENAI_CONTENT_TYPES,
  VALID_OPENAI_MESSAGE_TYPES,
} from "../schema/index.js";

const require = createRequire(import.meta.url);
const rustOpenai = require("../../../../../rust/openai-format/index.cjs");

export { VALID_OPENAI_CONTENT_TYPES, VALID_OPENAI_MESSAGE_TYPES };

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
 * Filter messages to OpenAI standard format.
 * Remove: thinking, redacted_thinking, signature, and other non-OpenAI blocks
 * opts.preserveCacheControl: keep cache_control on content blocks.
 */
export function filterToOpenAIFormat(body, opts) {
  if (!wireSafe(body) || (opts !== undefined && !wireSafe(opts))) {
    return origOpenai.filterToOpenAIFormat(body, opts);
  }
  const result = rustOpenai.filterToOpenAIFormat(body, opts);
  // The original mutates `body` in place (messages/tools/tool_choice) and
  // returns it; the wire can only return a new object. Callers like
  // translator/index.js use the return value, but tests and any caller that
  // inspects `body` afterwards rely on the mutation — copy the three
  // mutable keys back when the function actually ran (messages was an
  // array). Early-return bodies are returned untouched, matching the
  // original's no-mutation path.
  if (
    result !== null &&
    typeof result === "object" &&
    !Array.isArray(result) &&
    body !== null &&
    typeof body === "object" &&
    !Array.isArray(body) &&
    Array.isArray(body.messages)
  ) {
    body.messages = result.messages;
    if ("tools" in result) body.tools = result.tools;
    else delete body.tools;
    if ("tool_choice" in result) body.tool_choice = result.tool_choice;
    else delete body.tool_choice;
  }
  return result;
}
