import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { openaiToCursorRequest as origOpenaiToCursorRequest } from "./.openai-to-cursor.orig.js";
import { revive } from "../../../../../rust/openai-to-cursor-request/revive.mjs";

const require = createRequire(import.meta.url);
const rustCursor = require("../../../../../rust/openai-to-cursor-request/index.cjs");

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

// openaiToCursorRequest is ported to Rust (rust/openai-to-cursor-request).
// Pure function — no state, no mutation, no entropy; model/stream/
// credentials are accepted but unused (same as the original). The result
// is run through `revive`: on the binary-wire path index.cjs's rDyn decoder
// has no marker tags, so port-emitted `{"$undefined": true}` markers
// (e.g. `arguments: JSON.stringify(undefined)`) arrive as plain objects.
export function openaiToCursorRequest(model, body, stream, credentials) {
  if (
    !wireSafe(model) ||
    !wireSafe(body) ||
    !wireSafe(stream) ||
    !wireSafe(credentials)
  ) {
    return origOpenaiToCursorRequest(model, body, stream, credentials);
  }
  return revive(
    rustCursor.openaiToCursorRequest(model, body, stream, credentials),
  );
}

register(FORMATS.OPENAI, FORMATS.CURSOR, openaiToCursorRequest, null);
