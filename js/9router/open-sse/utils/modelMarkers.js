// Claude Code appends a bracketed context marker to the model name when the
// 1M-context beta is toggled on: `claude-opus-5` becomes `claude-opus-5[1m]`.
// The marker is a client-side annotation, not part of any model id: it never
// matches a combo name, an alias or a `provider/model` pair, so a request that
// carries it dies at model resolution with "Invalid model format".
//
// The capability itself travels in the `anthropic-beta: context-1m-2025-08-07`
// header, which is forwarded untouched — stripping the marker is enough to let
// the request route normally and still reach the upstream as a 1M request.
//
// Ported to Rust (rust/model-markers).
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustMarkers = require("../../../../rust/model-markers/index.cjs");

// Returns { model, contextMarker } — contextMarker is null when there is none.
export function stripModelContextMarker(...args) {
  return rustMarkers.stripModelContextMarker(...args);
}
