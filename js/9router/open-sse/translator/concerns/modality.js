// Strip multimodal content blocks a model cannot read, BEFORE translation.
// Driven by getCapabilitiesForModel: vision/audioInput/pdf. Replaces removed
// media with a short text placeholder so messages never become empty.
//
// Ported to Rust (rust/translator-concerns): stripUnsupportedModalities.
// The mutation crosses the bridge as replayable edits (`{"$ref": i}` items
// resolve against the array being replaced; N-API cannot mutate the caller).

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

const { stripUnsupportedModalitiesEdits } = rustConcerns;

// The JSON-path exports surface Rust errors as `Error` with a "TypeError: …"
// reason; restore the original exception type (same mapping as index.cjs).
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/;
const ERROR_CTORS = { TypeError, RangeError, SyntaxError, ReferenceError, URIError, EvalError };
function rustCall(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    const m = JS_ERRORS.exec(e?.message ?? "");
    if (m) throw new ERROR_CTORS[m[1]](m[2]);
    throw e;
  }
}
// Mid-mutation throws arrive as `{ edits, error }` data: partial edits must
// be replayed first, like the JS source's progressive mutation.
function rustDataError(text) {
  const m = JS_ERRORS.exec(text ?? "");
  if (m) throw new ERROR_CTORS[m[1]](m[2]);
  throw new Error(text);
}
function replayEdits(body, edits) {
  for (const e of edits) {
    let o = body;
    for (let k = 0; k < e.path.length - 1; k++) o = o[e.path[k]];
    const key = e.path[e.path.length - 1];
    if (e.op === "delete") {
      delete o[key];
      continue;
    }
    const old = o[key];
    o[key] = e.items.map((it) =>
      it !== null && typeof it === "object" && Object.keys(it).length === 1 && "$ref" in it
        ? old[it.$ref]
        : it
    );
  }
}

/**
 * Remove media blocks the model can't read, in-place on the source-format body.
 * @param {object} body - request body (source format)
 * @param {string} sourceFormat - one of FORMATS
 * @param {object} caps - capabilities from getCapabilitiesForModel
 * @returns {boolean} true if anything was stripped-eligible (cap false for some modality)
 */
export function stripUnsupportedModalities(body, sourceFormat, caps) {
  const res = rustCall(stripUnsupportedModalitiesEdits, body, sourceFormat, caps);
  replayEdits(body, res.edits);
  if (res.error) rustDataError(res.error);
  return res.result;
}
