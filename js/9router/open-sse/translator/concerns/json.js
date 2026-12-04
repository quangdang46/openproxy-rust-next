// Safe JSON.parse: non-string passthrough; on parse error return caller-chosen `fallback`.
// Ported to Rust (rust/translator-concerns).
import rustConcerns from "../../../rust-runtime/translator-concerns.js"

export function safeParseJSON(...args) {
  return rustConcerns.safeParseJSON(...args);
}
