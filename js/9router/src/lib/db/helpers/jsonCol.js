import rustDbHelpers from "../../../../rust-runtime/db-helpers.js"

// Rust port: rust/db-helpers. The JS bodies are disabled; Rust errors propagate.
export function parseJson(str, fallback = null) {
  return rustDbHelpers.parseJson(str, fallback);
}

export function stringifyJson(value) {
  return rustDbHelpers.stringifyJson(value);
}
