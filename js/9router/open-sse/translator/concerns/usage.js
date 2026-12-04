// Build OpenAI usage object. Caller computes prompt/completion/total (provider math).
// Optional details added only when > 0 (matches existing claude/gemini/codex behavior).
// Per-provider raw token field-map + math lives in Rust (rust/translator-concerns).
import rustConcerns from "../../../rust-runtime/translator-concerns.js"

export function buildUsage(...args) {
  return rustConcerns.buildUsage(...args);
}

// Convert provider-native usage object → OpenAI usage. Returns null if no extractor/raw.
export function toOpenAIUsage(...args) {
  return rustConcerns.toOpenAIUsage(...args);
}
