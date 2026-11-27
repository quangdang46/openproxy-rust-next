// Convert OpenAI-style message lists into a single prompt for the muse web chat.
//
// muse.ai's web UI is a single text box, so multi-turn context and system
// prompts are serialised into one message. Image parts are extracted separately
// so the executor can attach them as files.
//
// Rust port: rust/muse-web-prompt. Flattening logic is disabled in JS;
// Rust errors propagate.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustMuseWebPrompt = require("../../../../../rust/muse-web-prompt/index.cjs");

/**
 * Role/text pairs, using the same text extraction as `flattenMessages`.
 */
export function messageTurns(messages) {
  return rustMuseWebPrompt.messageTurns(messages);
}

/**
 * Flatten the full history into the single prompt typed into the muse.ai box.
 *
 * A lone user turn is sent verbatim; anything richer gets role headers plus an
 * [Instruction] suffix telling the agent to answer as the Assistant.
 */
export function flattenMessages(messages) {
  return rustMuseWebPrompt.flattenMessages(messages);
}
