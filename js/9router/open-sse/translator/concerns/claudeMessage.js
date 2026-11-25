import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

// openAICompletionToClaudeMessage: OpenAI chat.completion → Claude message.
// Ported to Rust (rust/translator-concerns).

export function openAICompletionToClaudeMessage(...args) {
  return rustConcerns.openAICompletionToClaudeMessage(...args);
}
