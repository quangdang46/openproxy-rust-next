import rustConcerns from "../../../rust-runtime/translator-concerns.js"

// Collapse an OpenAI content-part array: a lone text part becomes a plain string,
// otherwise the array is returned as-is. Cache-aware targets retain marked blocks.
// Ported to Rust (rust/translator-concerns).
export function collapseTextParts(...args) {
  return rustConcerns.collapseTextParts(...args);
}
