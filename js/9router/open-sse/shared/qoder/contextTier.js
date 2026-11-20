/**
 * Qoder context-window tiers.
 *
 * Each Qoder model_config ships a `context_config` list (e.g. 200K / 400K / 1M for
 * qmodel_38max) while `max_input_tokens` only carries the tier the IDE currently has
 * selected (~180K by default). The Qoder IDE lets the user switch tiers from the model
 * picker; a qodercli-style client (which is what 9router impersonates) has no picker,
 * so a long Claude-Code / Codex session that grew past the default tier is rejected
 * upstream even though the model itself supports 1M.
 *
 * This module emulates the IDE: estimate the prompt size, pick the smallest advertised
 * tier that fits (never below the model's current default), and mirror the choice into
 * the same three places the IDE writes:
 *   parameters.context_length
 *   chat_context.extra.ideModelConfigOverride.max_input_tokens
 *   model_config.max_input_tokens
 *
 * Override with QODER_CONTEXT_TIER = auto (default) | max | default | <tier name, e.g. 1M>.
 * Pure functions, no I/O — the executor wires them into buildQoderRequestBody.
 */

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustQoderContextTier = require("../../../../../rust/qoder-context-tier/index.cjs");

/** "200K" | "1M" | "204800" | 204800 → integer token count (0 when unparseable). */
// Rust port: rust/qoder-context-tier. The JS body is disabled; Rust errors propagate.
export function parseTierTokenCount(value) {
  return rustQoderContextTier.parseTierTokenCount(value);
}

/**
 * Normalize a model_config into sorted tiers: [{ name, tokenCount, isDefault }] ascending.
 * Accepts snake_case and camelCase shapes; returns [] when the model has no tiers.
 */
// Rust port: rust/qoder-context-tier. The JS body is disabled; Rust errors propagate.
export function getQoderContextTiers(modelConfig) {
  return rustQoderContextTier.getQoderContextTiers(modelConfig);
}

/**
 * Rough prompt-size estimate in tokens. CJK characters count ~1 token each, everything
 * else ~4 chars/token — the plain chars/4 rule underestimates Chinese/Japanese by up to
 * 4x, which is exactly when a tier decision matters.
 */
// Rust port: rust/qoder-context-tier. The JS body is disabled; Rust errors propagate.
export function estimateQoderPromptTokens(prompt) {
  return rustQoderContextTier.estimateQoderPromptTokens(prompt);
}

/**
 * Decide which tier a request should run under.
 *
 * @param {object} modelConfig   raw Qoder model_config (has context_config + max_input_tokens)
 * @param {{system?: string, messages?: any[], tools?: any[]}} prompt  what will be sent
 * @param {{preference?: string, headroom?: number}} [options]
 * @returns {{ tier: {name, tokenCount, isDefault}, estimatedTokens: number, reason: string } | null}
 *   null → leave the payload exactly as before (no tiers, or the default already fits).
 */
// Rust port: rust/qoder-context-tier. The JS body is disabled; Rust errors propagate.
export function resolveQoderContextTier(modelConfig, prompt, options) {
  return rustQoderContextTier.resolveQoderContextTier(modelConfig, prompt, options);
}

/**
 * Write the chosen tier into a Qoder chat payload (mutates + returns it).
 * Mirrors the IDE: parameters.context_length, ideModelConfigOverride, model_config.
 */
export function applyQoderContextTier(payload, tier) {
  if (!payload || !tier?.tokenCount) return payload;
  payload.parameters = { ...(payload.parameters || {}), context_length: tier.tokenCount };
  payload.chat_context = payload.chat_context || {};
  payload.chat_context.extra = {
    ...(payload.chat_context.extra || {}),
    ideModelConfigOverride: {
      ...(payload.chat_context.extra?.ideModelConfigOverride || {}),
      max_input_tokens: tier.tokenCount,
    },
  };
  if (payload.model_config && typeof payload.model_config === "object") {
    payload.model_config = { ...payload.model_config, max_input_tokens: tier.tokenCount };
  }
  return payload;
}
