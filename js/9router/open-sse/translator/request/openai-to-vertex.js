import { register } from "../index.js";
import { FORMATS } from "../formats.js";
import { createRequire } from "node:module";
import { openaiToVertexRequest as origOpenaiToVertexRequest } from "./.openai-to-vertex.orig.js";
import { getCapabilitiesForModel } from "../../providers/capabilities.js";
import { snapshotGeminiThoughtSignatures } from "../../services/thoughtSignatureStore.js";
import { revive } from "../../../../../rust/openai-to-vertex/revive.mjs";

const require = createRequire(import.meta.url);
const rustVertex = require("../../../../../rust/openai-to-vertex/index.cjs");

// Mirrors index.cjs's wDyn encoder: returns false for anything the wire
// cannot represent. `seen` tracks the current recursion path only, so DAG
// sharing stays wire-safe like wDyn. Map, Set, Date and typed arrays DO
// cross the JSON path (as $map/$set/$date/$bytes markers), so their contents
// are checked recursively — but NOT the binary wire, which rejects them and
// falls back to the JSON path inside index.cjs. bigint/function/symbol are
// not wire-safe here.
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

// openaiToVertexRequest is ported to Rust (rust/openai-to-vertex): the port
// delegates to the openai-to-gemini-request port, then applies
// postProcessForVertex. The port takes an injected `entropy` argument the
// production signature does not have — same contract as the gemini adapter:
//   now        -> real Date.now() (generateSessionId's timestamp suffix)
//   uuids      -> empty: the port falls back to a real random v4 per call
//   rands      -> real Math.random() values for generateProjectId
//   thoughtSigs-> snapshot of the synchronous thoughtSignatureStore memory
//                 layer, family-filtered for `model`
//   maxOutput  -> getCapabilitiesForModel(null, model).maxOutput, injected
//                 only on the claude path (mirrors the gemini adapter)
function rustEntropy(model) {
  const isClaude =
    typeof model === "string" && model.toLowerCase().includes("claude");
  return {
    now: Date.now(),
    uuids: [],
    rands: [
      Math.random(), Math.random(), Math.random(), Math.random(),
      Math.random(), Math.random(), Math.random(), Math.random(),
    ],
    thoughtSigs: snapshotGeminiThoughtSignatures(model),
    maxOutput: isClaude ? getCapabilitiesForModel(null, model).maxOutput : undefined,
  };
}

export function openaiToVertexRequest(model, body, stream, credentials = null) {
  if (
    !wireSafe(model) ||
    !wireSafe(body) ||
    !wireSafe(stream) ||
    !wireSafe(credentials)
  ) {
    return origOpenaiToVertexRequest(model, body, stream, credentials);
  }
  return revive(
    rustVertex.openaiToVertexRequest(model, body, stream, credentials, rustEntropy(model))
  );
}

// Register
register(FORMATS.OPENAI, FORMATS.VERTEX, openaiToVertexRequest, null);
