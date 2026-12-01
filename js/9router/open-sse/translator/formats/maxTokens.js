// Max-tokens helpers, ported to Rust (rust/max-tokens, crate max-tokens-rs).
// Rust errors propagate — no fallback to the old JS logic.
//
// The binary wire cannot carry values JSON has no shape for — functions,
// symbols, circular references, or class instances with own behavior
// (e.g. `{ valueOf() {…} }`). For those rare arguments the call delegates
// to the preserved original at ./.maxTokens.orig.js (which is also the
// parity oracle together with rust/max-tokens/parity-manual.mjs); everything
// else runs in Rust.

import { createRequire } from "node:module";
import * as origMaxTokens from "./.maxTokens.orig.js";

const require = createRequire(import.meta.url);
const rustMaxTokens = require("../../../../../rust/max-tokens/index.cjs");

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
 * Adjust max_tokens based on request context
 * @param {object} body - Request body
 * @param {number} [ceiling=DEFAULT_MAX_TOKENS] - Upper bound for max_tokens.
 * @returns {number} Adjusted max_tokens
 */
export function adjustMaxTokens(body, ceiling) {
  if (!wireSafe(body) || (ceiling !== undefined && !wireSafe(ceiling))) {
    return origMaxTokens.adjustMaxTokens(body, ceiling);
  }
  return rustMaxTokens.adjustMaxTokens(body, ceiling);
}
