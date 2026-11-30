// Nous Research provider helpers — catalogue normalization + API-key probe.
//
// The five pure functions are ported to Rust (rust/nous); the URL/credential
// constants below stay JS because providers/registry/nous.js imports them.
// Rust errors propagate — no fallback to the old JS logic.

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rustNous = require("../../../../rust/nous/index.cjs");

export const NOUS_INFERENCE_BASE_URL = "https://inference-api.nousresearch.com/v1";
export const NOUS_CHAT_COMPLETIONS_URL = `${NOUS_INFERENCE_BASE_URL}/chat/completions`;
export const NOUS_MODELS_URL = `${NOUS_INFERENCE_BASE_URL}/models`;
export const NOUS_PORTAL_BASE_URL = "https://portal.nousresearch.com";
export const NOUS_DEVICE_CODE_URL = `${NOUS_PORTAL_BASE_URL}/api/oauth/device/code`;
export const NOUS_TOKEN_URL = `${NOUS_PORTAL_BASE_URL}/api/oauth/token`;
export const NOUS_AGENT_KEY_URL = `${NOUS_PORTAL_BASE_URL}/api/oauth/agent-key`;
export const NOUS_OAUTH_CLIENT_ID = "hermes-cli";
export const NOUS_OAUTH_SCOPE = "inference:invoke inference:mint_agent_key";

// Use a current free-tier text model for the one-token credential probe so
// validating a Portal key or OAuth token never consumes paid credits. Only
// successful inference proves the Bearer credential was accepted; Nous can
// return 4xx responses before authentication (e.g. 402 when Authorization is absent).
export const NOUS_VALIDATION_MODEL = "poolside/laguna-xs-2.1:free";

/**
 * Normalize the OpenAI-style Nous catalogue for 9router model selectors.
 * The live endpoint also returns embedding and image-only entries, which are
 * not valid chat models and must not be offered by the LLM route.
 */
export function normalizeNousModels(payload) {
  return rustNous.normalizeNousModels(payload);
}

/**
 * Return the live zero-cost text catalogue used by the provider detail page,
 * sorted by contextLength descending so the largest windows appear first.
 */
export function normalizeNousFreeModels(payload) {
  return rustNous.normalizeNousFreeModels(payload);
}

/**
 * Build the credential probe shared by initial validation and saved-connection
 * tests. Nous exposes /models publicly, so only an authenticated inference
 * request can prove that a Portal API key or OAuth token is accepted.
 */
export function createNousApiKeyProbe(apiKey) {
  return rustNous.createNousApiKeyProbe(apiKey);
}

export function isNousApiKeyAccepted(status) {
  return rustNous.isNousApiKeyAccepted(status);
}

export function getNousApiKeyValidationError(status) {
  return rustNous.getNousApiKeyValidationError(status);
}
