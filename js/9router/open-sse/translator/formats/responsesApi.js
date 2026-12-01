// Responses API format helpers, ported to Rust (rust/responsesapi-rs,
// crate responsesapi_rs). Rust errors propagate — no fallback to the old
// JS logic.
//
// clampResponsesCallId's Date.now() fallback is resolved here and passed
// through the trailing `entropy` arg, matching the recorded oracle contract.
//
// The binary wire cannot carry values JSON has no shape for — BigInt,
// functions, symbols, class instances (Date/Map/Uint8Array), or circular
// references. For those rare arguments the call delegates to the preserved
// original at ./.responsesApi.orig.js (which is also the parity oracle
// together with rust/responsesapi-rs/parity-manual.mjs); everything else
// runs in Rust.

import { createRequire } from "node:module";
import * as origResponsesApi from "./.responsesApi.orig.js";

const require = createRequire(import.meta.url);
const rustResponsesApi = require("../../../../../rust/responsesapi-rs/index.cjs");

export const MAX_RESPONSES_CALL_ID_LEN = 64;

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

const viaRust = (rustFn, origFn, args) =>
  args.every((a) => wireSafe(a)) ? rustFn(...args) : origFn(...args);

/**
 * Normalize Responses API input to array format.
 * Accepts string or array, returns array of message items.
 */
export function normalizeResponsesInput(input) {
  return viaRust(
    rustResponsesApi.normalizeResponsesInput,
    origResponsesApi.normalizeResponsesInput,
    [input]
  );
}

// Strict Responses upstreams reject overlong call_ids with InputValidationError (#393).
export function clampResponsesCallId(id) {
  return viaRust(
    (i) => rustResponsesApi.clampResponsesCallId(i, { now: Date.now() }),
    origResponsesApi.clampResponsesCallId,
    [id]
  );
}

// Single-stringify: objects → JSON once; valid JSON strings pass through untouched.
export function coerceResponsesArguments(value) {
  return viaRust(
    rustResponsesApi.coerceResponsesArguments,
    origResponsesApi.coerceResponsesArguments,
    [value]
  );
}

// function_call_output.output must be a string — never null/object.
export function coerceResponsesOutput(value) {
  return viaRust(
    rustResponsesApi.coerceResponsesOutput,
    origResponsesApi.coerceResponsesOutput,
    [value]
  );
}

/**
 * Convert OpenAI Responses API format to standard chat completions format.
 */
export function convertResponsesApiFormat(body) {
  return viaRust(
    rustResponsesApi.convertResponsesApiFormat,
    origResponsesApi.convertResponsesApiFormat,
    [body]
  );
}
