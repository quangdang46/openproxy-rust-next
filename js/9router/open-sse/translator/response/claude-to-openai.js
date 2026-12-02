import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { claudeToOpenAIResponse as origClaudeToOpenAIResponse } from "./.claude-to-openai.orig.js";
import { revive } from "../../../../../rust/claude-to-openai-response/revive.mjs";

const require = createRequire(import.meta.url);
const rustClaude = require("../../../../../rust/claude-to-openai-response/index.cjs");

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

// claudeToOpenAIResponse is ported to Rust (rust/claude-to-openai-response).
// Rust errors propagate — no fallback to the old JS logic. The port uses the
// staged contract `(chunk, state, { now }) -> { response, state }`: `now`
// replaces every `Date.now()` (msg_ fallback id + per-chunk created seconds),
// and the mutated `state` clone is copied back onto the caller's object (the
// original mutates in place). The original returns an ARRAY of chunk objects
// or null — the staged `response` carries that same array.
//
// The result is run through `revive`: on the binary-wire path index.cjs's
// rDyn decoder has no marker tags, so port-emitted `{"$map": ...}` /
// `{"$set": ...}` / `{"$undefined": true}` markers (state.toolCalls is a Map,
// sparse state values) arrive as plain objects and must become real
// Map/Set/undefined again — the JSON path already revives.
//
// The original embeds the live `toolCall` object (the same reference stored
// in `state.toolCalls`) inside the content_block_start chunk's delta — later
// `input_json_delta` events mutate `toolCall.function.arguments`, and
// deferred readers (e.g. tests that JSON.stringify the collected chunks
// after the stream ends) must see the accumulated value. Object identity
// cannot cross the Rust wire, so the adapter re-links `arguments` as a
// getter that resolves against the CURRENT `state.toolCalls` entry (matched
// by the static `index`+`id` pair) at read time.
const linkToolCallArgs = (chunks, state) => {
  if (!Array.isArray(chunks)) return;
  for (const c of chunks) {
    const tcs = c?.choices?.[0]?.delta?.tool_calls;
    if (!Array.isArray(tcs)) continue;
    for (const tc of tcs) {
      const fn = tc?.function;
      // Only the start chunk embeds the shared toolCall — it carries
      // type:"function" + a name key. Delta chunks are fresh per-event
      // objects ({index, id, function:{arguments}} only).
      if (tc?.type !== "function" || !fn || typeof fn !== "object" || !("name" in fn))
        continue;
      const idx = tc.index;
      const id = tc.id;
      const fallback = fn.arguments;
      Object.defineProperty(fn, "arguments", {
        enumerable: true,
        configurable: true,
        get() {
          const m = state?.toolCalls;
          if (m instanceof Map) {
            for (const v of m.values()) {
              if (
                v &&
                typeof v === "object" &&
                v.index === idx &&
                v.id === id &&
                v.function
              ) {
                return v.function.arguments;
              }
            }
          }
          return fallback;
        },
      });
    }
  }
};

// `state` as an Array or Map/Set/Date instance is delegated to the
// original: JS arrays accept named props (messageId, model, toolCalls, …)
// that are invisible to JSON and cannot round-trip through the wire;
// Map/Set/Date states take expando props for the same reason. Map/Set
// VALUES inside state (toolCalls, toolNameMap) cross fine as markers.
export function claudeToOpenAIResponse(chunk, state) {
  if (
    !wireSafe(chunk) ||
    state === undefined ||
    Array.isArray(state) ||
    state instanceof Map ||
    state instanceof Set ||
    state instanceof Date ||
    !wireSafe(state)
  ) {
    return origClaudeToOpenAIResponse(chunk, state);
  }
  const r = rustClaude.claudeToOpenAIResponse(chunk, state, {
    now: Date.now(),
  });
  if (r && typeof r === "object") {
    const rs = revive(r.state);
    const rr = revive(r.response);
    linkToolCallArgs(rr, state);
    if (
      rs &&
      typeof rs === "object" &&
      state &&
      typeof state === "object"
    ) {
      for (const k of Object.keys(rs)) state[k] = rs[k];
    }
    return rr;
  }
  return r;
}

register(FORMATS.CLAUDE, FORMATS.OPENAI, null, claudeToOpenAIResponse);
