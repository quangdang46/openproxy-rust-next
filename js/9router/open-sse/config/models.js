import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOpenSseConfig = require("../../../../rust/open-sse-config/index.cjs");

// Model metadata registry
// Only define models that differ from DEFAULT_MODEL_INFO
// Custom entries are merged over default
const DEFAULT_MODEL_INFO = {
  type: ["chat"],
  contextWindow: 200000,
};

export const MODEL_INFO = {};

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function getModelInfo(modelId) {
  return rustOpenSseConfig.getModelInfo(modelId);
}
