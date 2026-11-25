// Ported to Rust (rust/provider-utils). The PROVIDERS registry is embedded in
// the crate as a JSON snapshot (providers.json, generated from
// open-sse/providers/index.js at port time) — regenerate it when the registry
// changes. `normalizeThinkingConfig` deletes `body.thinking` in place; the
// port returns an edit list replayed below.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProvider = require("../../../../rust/provider-utils/index.cjs");

// Resolve the API type (chat vs responses) for an openai-compatible node.
// The stored apiType on the connection's providerSpecificData (kept in sync with
// the node on create/update) is authoritative. Falls back to the node ID
// substring for legacy nodes created before apiType was persisted — their IDs
// embed the type: openai-compatible-<chat|responses>-<uuid>.
export const resolveOpenAICompatibleApiType = rustProvider.resolveOpenAICompatibleApiType;

// Detect request format from body structure
export const detectFormat = rustProvider.detectFormat;

// Get target format for provider
export const getTargetFormat = rustProvider.getTargetFormat;

// Resolve which transport to use for a provider given the client sourceFormat.
export const resolveTransport = rustProvider.resolveTransport;

// Check if last message is from user
export const isLastMessageFromUser = rustProvider.isLastMessageFromUser;

// Check if request has thinking config
export const hasThinkingConfig = rustProvider.hasThinkingConfig;

// Normalize provider-native thinking config based on last message role.
// OpenAI tool results continue a user turn and must retain its thinking intent.
export function normalizeThinkingConfig(body) {
  const { edits } = rustProvider.normalizeThinkingConfigEdits(body);
  for (const e of edits || []) {
    try {
      let o = body;
      for (let i = 0; i < e.path.length - 1; i++) o = o[e.path[i]];
      if (e.op === "delete") delete o[e.path[e.path.length - 1]];
      else o[e.path[e.path.length - 1]] = e.value;
    } catch (_) {
      // frozen/proxy fail-open — same as the original's semantics
    }
  }
  return body;
}
