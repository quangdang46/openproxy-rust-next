// Strip request params a given provider/model rejects upstream (e.g. HTTP 400).
// Config-driven: add a rule instead of scattering `delete body.x` across executors.
//
// Ported to Rust (rust/translator-concerns): stripUnsupportedParams. The
// in-place mutation crosses the bridge as replayable edits. The only
// capability-table read (`getCapabilitiesForModel().maxOutput`, volcengine-ark
// clamps) stays in JS and is passed lazily — exactly when the ported rules
// would reach it — preserving throw behavior for exotic model values.

import { createRequire } from "node:module";
import { getCapabilitiesForModel } from "../../providers/capabilities.js";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

const { stripUnsupportedParamsEdits } = rustConcerns;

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
function replayEdits(body, edits) {
  for (const e of edits) {
    let o = body;
    for (let k = 0; k < e.path.length - 1; k++) o = o[e.path[k]];
    const key = e.path[e.path.length - 1];
    if (e.op === "delete") {
      delete o[key];
      continue;
    }
    o[key] = e.value;
  }
}

// The Rust port needs `getCapabilitiesForModel(provider, model).maxOutput`
// only inside the volcengine-ark clamp rules (glm-5 / kimi). Compute it lazily
// under the same conditions the JS source reaches it — calling it eagerly
// would throw for model values the original never inspects.
function modelMaxOutput(provider, model) {
  if (provider === "volcengine-ark" && /glm-5|kimi/i.test(String(model))) {
    const v = getCapabilitiesForModel(provider, model).maxOutput;
    return v === undefined ? null : v;
  }
  return null;
}

// Remove unsupported params from body in place; returns body.
export function stripUnsupportedParams(provider, model, body) {
  const res = rustCall(
    stripUnsupportedParamsEdits,
    provider,
    model,
    body,
    modelMaxOutput(provider, model)
  );
  replayEdits(body, res.edits);
  return body;
}
