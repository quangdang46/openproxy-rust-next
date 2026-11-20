import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustKiroIdp = require("../../../../../rust/kiro-external-idp/index.cjs");

const MICROSOFT_TOKEN_ENDPOINT_HOSTS = new Set([
  "login.microsoftonline.com",
  "login.microsoft.com",
  "login.windows.net",
]);

const DEFAULT_REGION = "us-east-1";
const DEFAULT_EXPIRES_IN = 3600;

function normalizeString(value) {
  return typeof value === "string" ? value.trim() : "";
}

// Rust port: rust/kiro-external-idp. The JS body is disabled; Rust errors propagate.
export function validateMicrosoftTokenEndpoint(rawEndpoint) {
  return rustKiroIdp.validateMicrosoftTokenEndpoint(rawEndpoint);
}

// Rust port: rust/kiro-external-idp. The JS body is disabled; Rust errors propagate.
export function normalizeScope(scopes) {
  return rustKiroIdp.normalizeScope(scopes);
}

// Rust port: rust/kiro-external-idp. The JS body is disabled; Rust errors propagate.
export function decodeJwtPayload(jwt) {
  return rustKiroIdp.decodeJwtPayload(jwt);
}

// Rust port: rust/kiro-external-idp. The JS body is disabled; Rust errors propagate.
export function normalizeKiroExternalIdpAuth(rawAuth) {
  return rustKiroIdp.normalizeKiroExternalIdpAuth(rawAuth);
}

export function buildExternalIdpRefreshParams(refreshToken, providerSpecificData = {}) {
  const clientId = normalizeString(providerSpecificData.clientId || providerSpecificData.client_id);
  const tokenEndpoint = validateMicrosoftTokenEndpoint(providerSpecificData.tokenEndpoint || providerSpecificData.token_endpoint);
  const scope = normalizeScope(providerSpecificData.scope || providerSpecificData.scopes);

  if (!refreshToken) throw new Error("refresh token is required");
  if (!clientId) throw new Error("clientId is required for external_idp refresh");
  if (!scope) throw new Error("scope is required for external_idp refresh");

  return {
    tokenEndpoint,
    body: new URLSearchParams({
      grant_type: "refresh_token",
      client_id: clientId,
      refresh_token: refreshToken,
      scope,
    }),
    providerSpecificData: {
      ...providerSpecificData,
      authMethod: "external_idp",
      clientId,
      tokenEndpoint,
      scope,
    },
  };
}
