import { AI_PROVIDERS } from "../shared/constants/providers.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSrcLib = require("../../../../rust/src-lib/index.cjs");

/**
 * Detect xAI Grok models by id pattern (grok-*, Grok_*, etc).
 * @param {string} modelId
 * @returns {boolean}
 */
// Rust port: rust/src-lib. The JS body is disabled; Rust errors propagate.
export function isXaiModel(modelId) {
  return rustSrcLib.isXaiModel(modelId);
}

export function normalizeProviderId(provider) {
  if (typeof provider !== "string") return provider;

  const trimmed = provider.trim();
  if (AI_PROVIDERS[trimmed]) return trimmed;

  const slug = trimmed.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  if (AI_PROVIDERS[slug]) return slug;

  const providerByName = Object.values(AI_PROVIDERS).find(
    (entry) => entry.name?.toLowerCase() === trimmed.toLowerCase()
  );
  return providerByName?.id || trimmed;
}

// Rust port: rust/src-lib. The JS body is disabled; Rust errors propagate.
export function normalizeProviderSpecificData(provider, body = {}, providerSpecificData = null) {
  return rustSrcLib.normalizeProviderSpecificData(provider, body, providerSpecificData);
}
