// Safe JSON.parse: non-string passthrough; on parse error return caller-chosen `fallback`.
// Ported to Rust (rust/translator-concerns).
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

export function safeParseJSON(...args) {
  return rustConcerns.safeParseJSON(...args);
}
