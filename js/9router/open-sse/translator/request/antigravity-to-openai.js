import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { antigravityToOpenAIRequest as origAntigravityToOpenAIRequest } from "./.antigravity-to-openai.orig.js";
import { revive } from "../../../../../rust/antigravity-to-openai-request/revive.mjs";

const require = createRequire(import.meta.url);
const rustAntigravity = require("../../../../../rust/antigravity-to-openai-request/index.cjs");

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
      return false; // function, symbol
  }
};

// antigravityToOpenAIRequest is ported to Rust
// (rust/antigravity-to-openai-request). Pure function — no state, no
// mutation, no entropy. The result is run through `revive`: on the
// binary-wire path index.cjs's rDyn decoder has no marker tags, so
// port-emitted `{"$undefined": true}` markers (e.g. `role: undefined`)
// arrive as plain objects.
export function antigravityToOpenAIRequest(model, body, stream) {
  if (!wireSafe(model) || !wireSafe(body) || !wireSafe(stream)) {
    return origAntigravityToOpenAIRequest(model, body, stream);
  }
  return revive(rustAntigravity.antigravityToOpenAIRequest(model, body, stream));
}

register(FORMATS.ANTIGRAVITY, FORMATS.OPENAI, antigravityToOpenAIRequest, null);
