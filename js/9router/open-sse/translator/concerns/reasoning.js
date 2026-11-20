import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

// Build OpenAI delta carrying reasoning_content (optional leading assistant role)
// Ported to Rust (rust/translator-concerns).
export function reasoningDelta(...args) {
  return rustConcerns.reasoningDelta(...args);
}

// Lazily add the canonical OpenAI reasoning field when an upstream streams the
// vendor aliases instead: `reasoning` (string) and `reasoning_details[]`
// (OpenRouter-style lanes). Only ever ADDS the field — the aliases stay intact
// for clients that read them — and never touches a delta that already carries
// reasoning_content. Without this, OpenAI-shaped clients see no thinking at all:
// reasoningDelta()/the SSE→JSON aggregator/usage tracking all read
// reasoning_content.
// Ported to Rust (rust/translator-concerns).
export function liftReasoningAliases(...args) {
  return rustConcerns.liftReasoningAliases(...args);
}

// Extract reasoning text from a streamed OpenAI-compatible delta across vendor shapes:
//   - reasoning_content (GLM, Qwen, DeepSeek, Kimi, Step, Hunyuan)
//   - reasoning (some compat layers)
//   - reasoning_details[] (MiniMax reasoning_split=true): [{ text|content }]
// Returns concatenated reasoning string, or "" when none.
// Ported to Rust (rust/translator-concerns).
export function extractReasoningText(...args) {
  return rustConcerns.extractReasoningText(...args);
}
