import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import {
  kiroToClaudeResponse as origKiroToClaudeResponse,
  kiroToClaudeNonStreaming as origKiroToClaudeNonStreaming,
} from "./.kiro-to-claude.orig.js";
import { revive } from "../../../../../rust/kiro-to-claude-response/revive.mjs";

const require = createRequire(import.meta.url);
const rustKiro = require("../../../../../rust/kiro-to-claude-response/index.cjs");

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

// `state` as an Array or Map/Set/Date instance is delegated to the
// original: JS arrays accept named props (messageStartSent, toolCalls, …)
// that are invisible to JSON and cannot round-trip through the wire;
// Map/Set/Date states take expando props for the same reason. Map/Set
// VALUES inside state (toolCalls, toolArgBuffers, toolNameMap) cross fine
// as markers.
const stateDelegated = (state) =>
  state === undefined ||
  Array.isArray(state) ||
  state instanceof Map ||
  state instanceof Set ||
  state instanceof Date;

// kiroToClaudeResponse / kiroToClaudeNonStreaming are ported to Rust
// (rust/kiro-to-claude-response). Rust errors propagate — no fallback to
// the old JS logic. The streaming port uses the staged contract
// `(chunk, state, { now }) -> { response, state }`: `now` replaces every
// `Date.now()` (msg_/toolu_ fallbacks), and the mutated `state` clone is
// copied back onto the caller's object (the original mutates in place).
// The original returns an ARRAY of Claude events or null — the staged
// `response` carries that same array. String chunks (SSE lines, `data:`,
// `[DONE]`) are handled inside the port.
//
// Results are run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$map": ...}` /
// `{"$set": ...}` / `{"$undefined": true}` markers (state.toolCalls /
// toolArgBuffers / toolNameMap are Maps; restored tool names may be
// undefined) arrive as plain objects and must become real Map/Set/
// undefined again — the JSON path already revives.
export function kiroToClaudeResponse(chunk, state) {
  if (!wireSafe(chunk) || stateDelegated(state) || !wireSafe(state)) {
    return origKiroToClaudeResponse(chunk, state);
  }
  const r = rustKiro.kiroToClaudeResponse(chunk, state, {
    now: Date.now(),
  });
  if (r && typeof r === "object") {
    const rs = revive(r.state);
    const rr = revive(r.response);
    if (rs && typeof rs === "object" && state && typeof state === "object") {
      for (const k of Object.keys(rs)) state[k] = rs[k];
    }
    return rr;
  }
  return r;
}

// kiroToClaudeNonStreaming is a defensive helper for non-streaming
// callers; same port, staged `(data, { now }) -> result`.
export function kiroToClaudeNonStreaming(data) {
  if (!wireSafe(data)) {
    return origKiroToClaudeNonStreaming(data);
  }
  const r = rustKiro.kiroToClaudeNonStreaming(data, { now: Date.now() });
  return revive(r);
}

register(FORMATS.KIRO, FORMATS.CLAUDE, null, kiroToClaudeResponse);
