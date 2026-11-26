// Pricing rates for AI models — all rates in $/1M tokens
//
// Fallback order (first match wins):
//   1. PROVIDER_PRICING[provider][model]  — provider-specific override
//   2. FREE_MODEL_NAMESPACES               — upstream bills these at $0
//   3. MODEL_PRICING[model]               — canonical model price (provider-agnostic)
//   4. PATTERN_PRICING                    — glob pattern match (e.g. "codex-*")
//
// Rust port: rust/provider-pricing. The JS bodies and data tables are
// disabled; the tables are served from the Rust crate's pricing-data.json
// snapshot. Rust errors propagate.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProviderPricing = require("../../../../rust/provider-pricing/index.cjs");

const decode = (v) => v;

export const FREE_MODEL_NAMESPACES = rustProviderPricing.FREE_MODEL_NAMESPACES();
export const ZERO_PRICING = rustProviderPricing.ZERO_PRICING();
export const MODEL_PRICING = rustProviderPricing.MODEL_PRICING();
export const PROVIDER_PRICING = rustProviderPricing.PROVIDER_PRICING();
export const PATTERN_PRICING = rustProviderPricing.PATTERN_PRICING();

/** True when the model id sits in a namespace upstream bills at $0. */
export function isFreeModel(model) {
  return rustProviderPricing.isFreeModel(model);
}

/**
 * Match a model ID against a glob pattern (* = wildcard). Case-insensitive:
 * registry ids mix casing (e.g. "MiniMax-M2.5" vs "minimax-m2.5").
 */
export function matchPattern(pattern, model) {
  return rustProviderPricing.matchPattern(pattern, model);
}

/**
 * Resolve pricing for a model using the 4-step fallback chain:
 *   1. PROVIDER_PRICING[provider][model]
 *   2. free namespace (upstream bills $0)
 *   3. MODEL_PRICING[model]
 *   4. PATTERN_PRICING (glob match)
 */
export function getPricingForModel(provider, model) {
  return rustProviderPricing.getPricingForModel(provider, model);
}

/**
 * Get all provider pricing (for UI / API).
 * Returns PROVIDER_PRICING — consumers should fall back to MODEL_PRICING for unlisted models.
 */
export function getDefaultPricing() {
  return rustProviderPricing.getDefaultPricing();
}

/** Format cost for display */
export function formatCost(cost) {
  return rustProviderPricing.formatCost(cost);
}

/** Calculate cost from tokens and pricing */
export function calculateCostFromTokens(tokens, pricing) {
  return rustProviderPricing.calculateCostFromTokens(tokens, pricing);
}
