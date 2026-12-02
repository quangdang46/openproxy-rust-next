import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import {
  openaiToClaudeRequest as origOpenaiToClaudeRequest,
  openaiToClaudeRequestForAntigravity as origOpenaiToClaudeRequestForAntigravity,
} from "./.openai-to-claude.orig.js";
import { getCapabilitiesForModel } from "../../providers/capabilities.js";
import { revive } from "../../../../../rust/openai-to-claude-request/revive.mjs";

const require = createRequire(import.meta.url);
const rustOpenaiToClaude = require("../../../../../rust/openai-to-claude-request/index.cjs");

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

// openaiToClaudeRequest / openaiToClaudeRequestForAntigravity are ported to
// Rust (rust/openai-to-claude-request). Pure functions — no state, no
// entropy. The Rust port cannot call the capabilities crate (every crate
// exports the shared `rustAnythingWireInit` napi symbol), so the original's
// `getCapabilitiesForModel(null, model).maxOutput` lookup is injected as
// `env.maxOutput` — the same call the original makes, preserving its throw
// behavior on exotic `model` values.
function rustEnv(model) {
  return { maxOutput: getCapabilitiesForModel(null, model).maxOutput };
}

export function openaiToClaudeRequest(model, body, stream) {
  if (!wireSafe(model) || !wireSafe(body) || !wireSafe(stream)) {
    return origOpenaiToClaudeRequest(model, body, stream);
  }
  return revive(
    rustOpenaiToClaude.openaiToClaudeRequest(model, body, stream, rustEnv(model))
  );
}

export function openaiToClaudeRequestForAntigravity(model, body, stream) {
  if (!wireSafe(model) || !wireSafe(body) || !wireSafe(stream)) {
    return origOpenaiToClaudeRequestForAntigravity(model, body, stream);
  }
  return revive(
    rustOpenaiToClaude.openaiToClaudeRequestForAntigravity(
      model,
      body,
      stream,
      rustEnv(model)
    )
  );
}

// Register
register(FORMATS.OPENAI, FORMATS.CLAUDE, openaiToClaudeRequest, null);
