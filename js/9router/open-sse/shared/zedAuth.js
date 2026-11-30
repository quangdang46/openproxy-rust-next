// Zed hosted LLM aggregator — auth + model-catalog helpers.
//
// The six pure helpers (verifier codec, callback parser, auth header,
// org-id resolver, model mapper) are ported to Rust (rust/zed-auth);
// crypto keygen/decrypt, fetch, and caches stay JS. Rust errors propagate —
// no fallback to the old JS logic.

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rustZedAuth = require("../../../../rust/zed-auth/index.cjs");

export {
  ZED_WEB_BASE_URL,
  ZED_CLOUD_BASE_URL,
  ZED_LLM_BASE_URL,
  ZED_HEADERS,
  createZedNativeAuthData,
  decryptZedAccessToken,
  fetchZedAuthenticatedUser,
  fetchZedLlmToken,
  shouldRefreshZedLlmToken,
  zedLlmFetch,
  resolveZedModels,
  clearZedCaches,
} from "./.zedAuth.orig.js";

/** Encode a PEM private key as an opaque verifier (flows through the OAuth codeVerifier slot). */
export function encodeZedPrivateKeyVerifier(privateKeyPem) {
  return rustZedAuth.encodeZedPrivateKeyVerifier(privateKeyPem);
}

export function decodeZedPrivateKeyVerifier(verifier) {
  return rustZedAuth.decodeZedPrivateKeyVerifier(verifier);
}

/** Parse the pasted native-app callback URL/JSON/query into userId + encrypted token. */
export function parseZedCallbackPayload(input) {
  return rustZedAuth.parseZedCallbackPayload(input);
}

export function buildZedUserAuthHeader(credentials) {
  return rustZedAuth.buildZedUserAuthHeader(credentials);
}

export function resolveZedOrganizationId(credentials, userInfo = null) {
  return rustZedAuth.resolveZedOrganizationId(credentials, userInfo);
}

export function mapZedModel(model) {
  return rustZedAuth.mapZedModel(model);
}
