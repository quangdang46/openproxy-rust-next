// Codex-specific tool JSON Schema compatibility.
//
// `https://chatgpt.com/backend-api/codex/responses` validates every function
// tool's `parameters` with a regex engine that does not implement Unicode
// property escapes. A `pattern` such as
//
//   "^(?!__.*__$)[^\\p{Cc}\\p{Cf}\\p{Zl}\\p{Zp}\"\\\\./\\[\\]]{1,200}$"
//
// is a perfectly valid ECMAScript `u`-mode regex, but Codex answers
//
//   400 Invalid schema for function 'Artifact': '^\p{Cc}...' is not a 'regex'
//   param: tools[0].parameters
//
// The request is deterministically malformed for this provider, so every
// account fails identically and the combo pays a full failover before landing
// somewhere that accepts it (#3922).
//
// Scope guardrail (#3667): this is NOT a global schema sanitizer. Providers
// that do support `\p{...}` keep the constraint untouched — the strip runs only
// on the Codex dispatch path, and only on `pattern` strings that actually
// contain a property escape. Everything else in the schema (including valid
// patterns) passes through byte-identical.
//
// Ported to Rust: rust/codex-tool-schema. `stats.removed` mutation stays in
// JS (object identity cannot cross the N-API bridge); the wrapper applies it
// with the same `++` numeric semantics and strict-mode TypeErrors.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSchema = require("../../../../rust/codex-tool-schema/index.cjs");

export function hasUnicodePropertyEscape(pattern) {
  return rustSchema.hasUnicodePropertyEscape(pattern);
}

// Remove only the `pattern` constraints Codex's validator rejects.
// Returns an equal-by-value schema; the JS source returned the same reference
// when nothing changed, but callers assign the result unconditionally.
export function stripCodexUnsupportedPatterns(schema, stats = { removed: 0 }) {
  const { schema: out, removed } = rustSchema.stripCodexUnsupportedPatternsCount(schema);
  if (removed > 0) {
    // Equivalent to `stats.removed++` × removed: numeric coercion plus the
    // same strict-mode TypeErrors for null/primitive stats.
    stats.removed = Number(stats.removed) + removed;
  }
  return out;
}
