import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

// Collapse an OpenAI content-part array: a lone text part becomes a plain string,
// otherwise the array is returned as-is. Cache-aware targets retain marked blocks.
// Ported to Rust (rust/translator-concerns).
export function collapseTextParts(...args) {
  return rustConcerns.collapseTextParts(...args);
}
