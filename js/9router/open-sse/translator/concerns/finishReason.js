import rustConcerns from "../../../rust-runtime/translator-concerns.js"

// Concern #6: finish_reason / stop_reason mapping.
// One entry per direction; switch by special format, default handles common providers.
// Ported to Rust (rust/translator-concerns).

// upstream finish/stop reason → OpenAI finish_reason
export function toOpenAIFinish(...args) {
  return rustConcerns.toOpenAIFinish(...args);
}

// OpenAI finish_reason → upstream stop reason
export function fromOpenAIFinish(...args) {
  return rustConcerns.fromOpenAIFinish(...args);
}
