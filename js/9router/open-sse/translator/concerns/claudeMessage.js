import rustConcerns from "../../../rust-runtime/translator-concerns.js"

// openAICompletionToClaudeMessage: OpenAI chat.completion → Claude message.
// Ported to Rust (rust/translator-concerns).

export function openAICompletionToClaudeMessage(...args) {
  return rustConcerns.openAICompletionToClaudeMessage(...args);
}
