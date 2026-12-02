import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { claudeToOpenAIRequest as origClaudeToOpenAIRequest } from "./.claude-to-openai.orig.js";
import { revive } from "../../../../../rust/claude-to-openai/revive.mjs";

const require = createRequire(import.meta.url);
const rustClaude = require("../../../../../rust/claude-to-openai/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing stays wire-safe like wDyn. Map, Set, Date and typed arrays DO
// cross the JSON path (as $map/$set/$date/$bytes markers), so their contents
// are checked recursively — but NOT the binary wire, which rejects them and
// falls back to the JSON path inside index.cjs. bigint/function/symbol are
// not wire-safe here (the Rust side treats them via markers, but custom
// toString/valueOf functions cannot cross).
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
      return false; // function, symbol, bigint
  }
};

// claudeToOpenAIRequest is ported to Rust (rust/claude-to-openai). Pure
// function — no state, no entropy, no env reads. `credentials` is unused by
// the original; `opts` defaults to {} and opts.preserveCacheControl gates
// cache_control flow (an explicit `null` opts throws inside the original,
// and the Rust port reproduces that — it is NOT normalized to {}).
// Documented approximation: the JS original mutates `msg.content` (bare
// object -> [obj]) on the caller's body while converting; the Rust port
// normalizes locally and leaves the input untouched — identical return
// value, no caller-visible mutation.
export function claudeToOpenAIRequest(model, body, stream, credentials, opts) {
  if (
    !wireSafe(model) ||
    !wireSafe(body) ||
    !wireSafe(stream) ||
    !wireSafe(credentials) ||
    !wireSafe(opts)
  ) {
    return origClaudeToOpenAIRequest(model, body, stream, credentials, opts);
  }
  return revive(
    rustClaude.claudeToOpenAIRequest(model, body, stream, credentials, opts)
  );
}

register(FORMATS.CLAUDE, FORMATS.OPENAI, claudeToOpenAIRequest, null);
