import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustDbHelpers = require("../../../../../../rust/db-helpers/index.cjs");

// Rust port: rust/db-helpers. The JS bodies are disabled; Rust errors propagate.
export function parseJson(str, fallback = null) {
  return rustDbHelpers.parseJson(str, fallback);
}

export function stringifyJson(value) {
  return rustDbHelpers.stringifyJson(value);
}
