import { deriveModelName } from "./namePatterns.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProviderModels = require("../../../../../rust/provider-models/index.cjs");

// Normalize version separators in a model id: hyphen between two digits becomes a dot.
// Registry ids use dots for versions ("claude-sonnet-4.5") but clients (CLIs, aliases)
// often send them with dashes ("claude-sonnet-4-5"). Only digit-digit hyphens are
// touched, so word/suffix hyphens stay intact ("-thinking", "-agentic", "qwen3-coder-next").
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function normalizeModelId(modelId) {
  return rustProviderModels.normalizeModelId(modelId);
}

// Model defaults centralized (was scattered as `m.kind || "llm"`, `quotaFamily || "normal"`, etc.)
export const MODEL_DEFAULTS = {
  kind: "llm",
  quotaFamily: "normal",
  strip: [],
  targetFormat: null
};

// Normalize a registry model entry: accept terse "id" string, fill name via regex when omitted.
// Override always wins (raw spread last); name falls back to regex → id.
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function normalizeModel(raw) {
  return rustProviderModels.normalizeModel(raw);
}

// Resolve model kind with default (accepts legacy `type` field)
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function modelKind(model) {
  return rustProviderModels.modelKind(model);
}
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function modelQuotaFamily(model) {
  return rustProviderModels.modelQuotaFamily(model);
}
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function modelStrip(model) {
  return rustProviderModels.modelStrip(model);
}
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function modelTargetFormat(model) {
  return rustProviderModels.modelTargetFormat(model);
}

// Per-model declared upstream formats (e.g. ["openai", "claude"]). Guards the
// sourceFormat-matched transport for multi-endpoint providers whose models differ
// in endpoint support (opencode-go: kimi/glm only do /chat/completions, minimax/qwen
// also do /messages, deepseek also does /responses).
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function modelSupportedFormats(model) {
  return rustProviderModels.modelSupportedFormats(model);
}
