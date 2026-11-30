import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rustClineEnvelope = require("../../../../rust/cline-envelope/index.cjs");

/**
 * Unwrap Cline's non-stream envelope: {"success":true,"data":{...choices...}}.
 *
 * Scoped to providers opting in via `transport.quirks.clineEnvelope` so no other
 * provider's body is ever rewritten. The error envelope ({"success":false,...})
 * never matches and passes through untouched. The opt-in set is a registry
 * snapshot embedded in the Rust crate (quirks-data.json); Rust errors propagate —
 * no fallback to the old JS logic.
 *
 * @param {object} body - Parsed upstream response body
 * @param {string} provider - Provider id or alias
 * @returns {object} The inner `data` object, or `body` unchanged
 */
export function unwrapClineEnvelope(body, provider) {
  return rustClineEnvelope.unwrapClineEnvelope(body, provider);
}
