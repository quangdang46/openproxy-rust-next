// Name-based vision detection — last resort when neither the catalog file nor
// the capability tables know a model.
//
// Rust port: rust/provider-capabilities (folded into the capabilities crate —
// capabilities.js was its only consumer). Rust errors propagate.

import rustProviderCapabilities from "../../rust-runtime/provider-capabilities.js"

// Does this model id look like a vision model? Name signal only.
export function looksLikeVisionModel(modelId) {
  return rustProviderCapabilities.looksLikeVisionModel(modelId);
}
