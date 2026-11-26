// Grok Web client-tool bridge (ported from OmniRoute tool-bridge/native-tools).
//
// Grok's web stream exposes four native tool cards (bash / readFile /
// webSearch / browsePage). When the client declares OpenAI `tools`, this
// bridge (1) injects a CLIENT_TOOLS manifest into the prompt so Grok can also
// call arbitrary tools via <tool_call> markup, and (2) maps native cards onto
// the best-matching declared tool by name/description/schema scoring — in both
// cases emitting standard OpenAI tool_calls back to the client.
//
// Ported to the `grok-web-tools-rs` native crate (all seven exports).

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const native = require("../../../../rust/grok-web-tools/index.cjs");

export function buildToolRegistry(body) {
  return native.buildToolRegistry(body);
}

export function buildClientToolManifest(registry, toolChoice) {
  return native.buildClientToolManifest(registry, toolChoice);
}

/** Parse OpenAI messages into Grok's single-message format, tool-aware. */
export function buildGrokMessage(messages, registry, toolChoice) {
  return native.buildGrokMessage(messages, registry, toolChoice);
}

/**
 * Map a Grok native toolUsageCard onto a declared client tool.
 * Returns an OpenAI tool_call, or null when nothing matches.
 */
export function mapNativeToolCard(card, cardId, registry) {
  return native.mapNativeToolCard(card, cardId, registry);
}

/** Extract <tool_call>{"name":...,"arguments":...}</tool_call> blocks from Grok's reply. */
export function parseClientToolCallMarkup(text, registry) {
  return native.parseClientToolCallMarkup(text, registry);
}

/** True while a <tool_call> block may still be streaming in. */
export function hasOpenToolCallMarkup(text) {
  return native.hasOpenToolCallMarkup(text);
}

/** Remove the injected manifest from text destined back to the client. */
export function stripClientToolManifest(text) {
  return native.stripClientToolManifest(text);
}
