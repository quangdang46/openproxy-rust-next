import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { randomUUID } from "node:crypto";
import { openaiToKiroRequest as origOpenaiToKiroRequest } from "./.openai-to-kiro.orig.js";
import { revive } from "../../../../../rust/openai-to-kiro-request/revive.mjs";

const require = createRequire(import.meta.url);
const rustKiro = require("../../../../../rust/openai-to-kiro-request/index.cjs");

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

// openaiToKiroRequest is ported to Rust
// (rust/openai-to-kiro-request). The staged contract takes a trailing
// `entropy` argument replacing the JS-side nondeterminism:
//   now  -> new Date().toISOString() timestamp (ms epoch)
//   uuid -> uuidv4() seed for toolUseId generation
// The result is run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$undefined": true}`
// markers arrive as plain objects. The port emits the upstream-model hint
// as an enumerable `__kiroUpstreamModel` (wire form); the JS contract is a
// non-enumerable `_kiroUpstreamModel`, so it is converted here.
export function openaiToKiroRequest(model, body, stream, credentials) {
  if (
    !wireSafe(model) ||
    !wireSafe(body) ||
    !wireSafe(stream) ||
    !wireSafe(credentials)
  ) {
    return origOpenaiToKiroRequest(model, body, stream, credentials);
  }
  const entropy = {
    now: Date.now(),
    uuid: randomUUID(),
  };
  const payload = revive(
    rustKiro.openaiToKiroRequest(model, body, stream, credentials, entropy)
  );
  if (payload !== null && typeof payload === "object" && "__kiroUpstreamModel" in payload) {
    const upstreamModel = payload.__kiroUpstreamModel;
    delete payload.__kiroUpstreamModel;
    Object.defineProperty(payload, "_kiroUpstreamModel", {
      value: upstreamModel,
      enumerable: false,
    });
  }
  return payload;
}

register(FORMATS.OPENAI, FORMATS.KIRO, openaiToKiroRequest, null);
