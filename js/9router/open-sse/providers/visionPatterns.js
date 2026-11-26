// Name-based vision detection — last resort when neither the catalog file nor
// the capability tables know a model.
//
// Rust port: rust/provider-capabilities (folded into the capabilities crate —
// capabilities.js was its only consumer). Rust errors propagate.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProviderCapabilities = require("../../../../rust/provider-capabilities/index.cjs");

// Does this model id look like a vision model? Name signal only.
export function looksLikeVisionModel(modelId) {
  return rustProviderCapabilities.looksLikeVisionModel(modelId);
}
