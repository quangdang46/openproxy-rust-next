// Per-provider login-capture configs for web-cookie providers.
//
// Each entry describes how to log the user in through a real (headed) browser
// window and what to harvest afterwards — pattern of OmniRoute's
// tokenExtractionConfig: open loginUrl, poll until every required token is
// present, then turn the browser context into a connection credential.

import rustWebLoginConfig from "../../rust-runtime/web-login-config.js"

/** @typedef {{ type: "cookie" | "localStorage", name: string }} TokenSource */

export const WEB_LOGIN_CONFIGS = {
  "grok-web": {
    loginUrl: "https://grok.com/",
    cookieDomain: ".grok.com",
    // sso appears on login; sso-rw follows. cf_clearance/__cf_bm ride along
    // when Cloudflare challenges the fresh profile — capture them all.
    tokenSources: [{ type: "cookie", name: "sso" }],
  },
  "chatgpt-web": {
    loginUrl: "https://chatgpt.com/",
    cookieDomain: ".chatgpt.com",
    // NextAuth splits large session tokens into `.0`, `.1`, … chunks.
    tokenSources: [{ type: "cookie", name: "__Secure-next-auth.session-token" }],
  },
  "gemini-web": {
    loginUrl: "https://gemini.google.com/",
    cookieDomain: ".google.com",
    // PSID alone identifies the session; PSIDTS rotates and is often absent.
    tokenSources: [
      { type: "cookie", name: "__Secure-1PSID" },
      { type: "cookie", name: "__Secure-1PSIDTS", optional: true },
    ],
  },
  "muse-web": {
    loginUrl: "https://muse.ai/",
    cookieDomain: ".muse.ai",
    // hatch_sess identifies the login; the rest rotate and only enrich the jar.
    tokenSources: [
      { type: "cookie", name: "hatch_sess" },
      { type: "cookie", name: "hatch_gw", optional: true },
      { type: "cookie", name: "hatch_vml", optional: true },
      { type: "cookie", name: "hatch_native_auth_device", optional: true },
    ],
  },
  // deepseek-web stores its credential in localStorage, not a cookie.
  // Stored as JSON {"value":"<base64-token>","__version":"0"} or raw token.
  "deepseek-web": {
    loginUrl: "https://chat.deepseek.com/sign_in",
    cookieDomain: ".deepseek.com",
    tokenSources: [{ type: "localStorage", name: "userToken" }],
    // The executor expects the raw token value, not a cookie header.
    credentialFrom: "localStorageValue",
    validateToken: (value) => {
      if (typeof value !== "string" || !value.trim()) return false;
      try {
        const parsed = JSON.parse(value);
        const token = typeof parsed?.value === "string" ? parsed.value : value;
        return typeof token === "string" && token.length >= 20;
      } catch {
        return value.length >= 20;
      }
    },
  },
  "uc-web": {
    loginUrl: "https://uncensored.com/",
    cookieDomain: ".uncensored.com",
    // Clerk hands every anonymous visitor a `__client` cookie, so its presence
    // alone would end the capture before the browser window even paints.
    // `__client_uat` only becomes a real timestamp once a session exists.
    tokenSources: [
      { type: "cookie", name: "__client" },
      {
        type: "cookie",
        name: "__client_uat",
        validateCookie: (value) => Number(value) > 0,
      },
    ],
  },
};

// Rust port: rust/web-login-config performs the lookup (including JS
// prototype-member semantics — e.g. "constructor" resolves truthy). Its
// result serializes the function-valued props (`validateToken`,
// `validateCookie`) as `{"$function": ...}` markers the wire cannot carry,
// so a non-null Rust result is mapped back to the live WEB_LOGIN_CONFIGS
// entry — same pattern as videoProviders' getVideoAdapter.
export function getWebLoginConfig(providerId) {
  const resolved = rustWebLoginConfig.getWebLoginConfig(providerId);
  if (resolved === null) return null;
  return WEB_LOGIN_CONFIGS[providerId] || null;
}

export function listWebLoginProviders() {
  return rustWebLoginConfig.listWebLoginProviders();
}
