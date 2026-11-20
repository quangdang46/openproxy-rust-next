import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOAuthHelpers = require("../../../../../rust/oauth-provider-helpers/index.cjs");

const BASE64_BLOCK_SIZE = 4;

// Rust port: rust/oauth-provider-helpers. The JS body is disabled; Rust
// errors propagate.
function validateXaiOAuthEndpoint(rawUrl, field) {
  return rustOAuthHelpers.validateXaiOAuthEndpoint(rawUrl, field);
}

// Rust port: rust/oauth-provider-helpers. The JS body is disabled; Rust
// errors propagate.
function decodeXaiIdTokenEmail(idToken) {
  return rustOAuthHelpers.decodeXaiIdTokenEmail(idToken);
}

// Rust port: rust/oauth-provider-helpers. The JS body is disabled; Rust
// errors propagate.
function decodeJwtPayload(jwt) {
  return rustOAuthHelpers.decodeJwtPayload(jwt);
}

// Rust port: rust/oauth-provider-helpers. The JS body is disabled; Rust
// errors propagate.
function extractEmailFromAccessToken(accessToken) {
  return rustOAuthHelpers.extractEmailFromAccessToken(accessToken);
}

export async function fetchKiroProfileArn(accessToken) {
  if (!accessToken) return null;
  try {
    const response = await fetch("https://codewhisperer.us-east-1.amazonaws.com/ListAvailableProfiles", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
        Authorization: `Bearer ${accessToken}`,
      },
      body: JSON.stringify({ maxResults: 10 }),
    });
    if (!response.ok) return null;
    const data = await response.json();
    return data.profiles?.find((p) => p.arn?.trim())?.arn?.trim() || null;
  } catch {
    return null;
  }
}

// Rust port: rust/oauth-provider-helpers. The JS body is disabled; Rust
// errors propagate.
export function extractCodexAccountInfo(idToken) {
  return rustOAuthHelpers.extractCodexAccountInfo(idToken);
}

export {
  BASE64_BLOCK_SIZE,
  validateXaiOAuthEndpoint,
  decodeXaiIdTokenEmail,
  decodeJwtPayload,
  extractEmailFromAccessToken,
};
