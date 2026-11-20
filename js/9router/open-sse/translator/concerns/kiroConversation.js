// Kiro conversation canonicalization — ported to Rust (rust/translator-concerns).
// See rust/translator-concerns/src/port.rs for the full implementation, which
// preserves the JS semantics verified against 1539 recorded cases + 508 manual
// parity checks (turn merging, tool pairing, id repair, schema normalization,
// validation error codes).

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

/**
 * Kiro rejects user turns with empty `content`, so a turn that only carries
 * tool results needs placeholder text. It must not read like a user
 * instruction: with "continue", models answer the word itself ("Nothing in
 * progress to continue") and drop the task they were in the middle of.
 */
export const KIRO_TOOL_RESULTS_PLACEHOLDER = "Tool results provided.";
export const KIRO_EMPTY_USER_PLACEHOLDER = "continue";

/** Placeholder content for a user turn with no text of its own. */
export function kiroEmptyUserContent(...args) {
  return rustConcerns.kiroEmptyUserContent(...args);
}

/** Normalize OpenAI- or Claude-shaped tool definitions into Kiro tool specs. */
export function normalizeKiroToolSpecs(...args) {
  return rustConcerns.normalizeKiroToolSpecs(...args);
}

/** Validate the final Kiro wire conversation without mutating it. */
export function validateKiroConversation(...args) {
  return rustConcerns.validateKiroConversation(...args);
}

/**
 * Produce a strict Kiro conversation: alternating turns, current user message,
 * adjacent one-to-one tool use/result pairs, and tool specs only on currentMessage.
 */
export function canonicalizeKiroConversation(...args) {
  return rustConcerns.canonicalizeKiroConversation(...args);
}
