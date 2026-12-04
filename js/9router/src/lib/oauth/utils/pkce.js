import crypto from "crypto";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOauthUtils = require("../../../../../../rust/oauth-utils/index.cjs");

/**
 * Generate PKCE code verifier (43-128 characters)
 *
 * @param {number} [bytes=32] number of random bytes (xAI uses 96)
 */
export function generateCodeVerifier(bytes = 32) {
  return crypto.randomBytes(bytes).toString("base64url");
}

/**
 * Generate PKCE code challenge from verifier (S256 method)
 */
// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function generateCodeChallenge(verifier) {
  return rustOauthUtils.generateCodeChallenge(verifier);
}

/**
 * Generate random state for CSRF protection
 */
export function generateState() {
  return crypto.randomBytes(32).toString("base64url");
}

/**
 * Generate complete PKCE pair
 */
export function generatePKCE(bytes = 32) {
  const codeVerifier = generateCodeVerifier(bytes);
  const codeChallenge = generateCodeChallenge(codeVerifier);
  const state = generateState();

  return {
    codeVerifier,
    codeChallenge,
    state,
  };
}
