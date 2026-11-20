import pkg from "../../package.json" with { type: "json" };
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustAuth = require("../../../../rust/cline-auth/index.cjs");

const APP_VERSION = pkg.version || "0.0.0";

// Ported to Rust (rust/cline-auth) — WorkOS JWT detection + header build.
export function getClineAccessToken(...args) {
  return rustAuth.getClineAccessToken(...args);
}

export function getClineAuthorizationHeader(...args) {
  return rustAuth.getClineAuthorizationHeader(...args);
}

export function buildClineHeaders(token, extraHeaders = {}) {
  const authorization = getClineAuthorizationHeader(token);
  const headers = {
    "HTTP-Referer": "https://cline.bot",
    "X-Title": "Cline",
    "User-Agent": `9Router/${APP_VERSION}`,
    "X-PLATFORM": process.platform || "unknown",
    "X-PLATFORM-VERSION": process.version || "unknown",
    "X-CLIENT-TYPE": "9router",
    "X-CLIENT-VERSION": APP_VERSION,
    "X-CORE-VERSION": APP_VERSION,
    "X-IS-MULTIROOT": "false",
    ...extraHeaders,
  };

  if (authorization) {
    headers.Authorization = authorization;
  }

  return headers;
}
