import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { randomUUID } from "node:crypto";
import { openaiToCommandCodeRequest as origOpenaiToCommandCodeRequest } from "./.openai-to-commandcode.orig.js";
import { revive } from "../../../../../rust/openai-to-commandcode/revive.mjs";

const require = createRequire(import.meta.url);
const rustCommandCode = require("../../../../../rust/openai-to-commandcode/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing stays wire-safe like wDyn. Map, Set, Date and typed arrays DO
// cross the JSON path (as $map/$set/$date/$bytes markers), so their contents
// are checked recursively — but NOT the binary wire, which rejects them and
// falls back to the JSON path inside index.cjs. bigint/function/symbol are
// not wire-safe here (the Rust side treats them via markers, but custom
// toString/valueOf functions — e.g. a session id object — cannot cross).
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

// openaiToCommandCodeRequest is ported to Rust
// (rust/openai-to-commandcode). The staged contract takes a trailing
// `entropy` argument replacing the JS-side nondeterminism:
//   now      -> new Date() for config.date (ms epoch)
//   uuid     -> randomUUID() fallback in toCommandCodeSessionUuid
//   cwd      -> process.cwd() for config.workingDir
//   platform -> process.platform for config.environment
// record/diff run under different temp cwds, so env reads are injected.
// The result is run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$undefined": true}`
// markers arrive as plain objects.
export function openaiToCommandCodeRequest(model, body, stream, credentials) {
  if (
    !wireSafe(model) ||
    !wireSafe(body) ||
    !wireSafe(stream) ||
    !wireSafe(credentials)
  ) {
    return origOpenaiToCommandCodeRequest(model, body, stream, credentials);
  }
  const entropy = {
    now: Date.now(),
    uuid: randomUUID(),
    cwd: process.cwd(),
    platform: process.platform,
  };
  return revive(
    rustCommandCode.openaiToCommandCodeRequest(model, body, stream, credentials, entropy)
  );
}

register(FORMATS.OPENAI, FORMATS.COMMANDCODE, openaiToCommandCodeRequest, null);
