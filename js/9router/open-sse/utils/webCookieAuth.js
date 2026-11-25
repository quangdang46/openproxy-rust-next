import webCookieAuthRust from "../../../../rust/web-cookie-auth/index.cjs";

export function stripCookieInputPrefix(rawValue) {
  return webCookieAuthRust.stripCookieInputPrefix(rawValue);
}

/**
 * Parse a JSON array of cookie objects (or a {cookies: [...]} export) into a header.
 *
 * Accepts the format exported by browser cookie-editor extensions / DevTools:
 * [{"name":"sso","value":"eyJ0eXAi...","domain":".example.com","path":"/"}]
 *
 * Only `name` and `value` are required. Extra fields are silently ignored —
 * they describe the cookie but are not part of the `Cookie` request header.
 *
 * Returns null if the input is not JSON (pass-through).
 * Throws on a JSON entry missing the required `name` or `value` field.
 */
export function parseJsonCookiesToHeader(rawValue) {
  return webCookieAuthRust.parseJsonCookiesToHeader(rawValue);
}

/** Normalize a complete cookie jar without treating a bare value as a session. */
export function normalizeCookieHeaderInput(rawValue) {
  return webCookieAuthRust.normalizeCookieHeaderInput(rawValue);
}

export function normalizeSessionCookieHeader(rawValue, defaultCookieName) {
  return webCookieAuthRust.normalizeSessionCookieHeader(rawValue, defaultCookieName);
}

/**
 * Parse a Cookie header into Playwright `addCookies()` entries.
 *
 * `__Host-` cookies must be host-only (no Domain attribute) — Chrome rejects
 * the whole batch with "Invalid cookie fields" when one carries a domain — and
 * the host must be concrete (no leading dot). Everything else gets `domain`.
 */
export function toPlaywrightCookies(rawValue, defaultDomain) {
  return webCookieAuthRust.toPlaywrightCookies(rawValue, defaultDomain);
}

/**
 * Extract a single cookie's value from whatever the user pasted. Handles:
 *   - bare value:                "eyJ0eXAi..."              → "eyJ0eXAi..."
 *   - single pair:               "sso=eyJ0eXAi..."          → "eyJ0eXAi..."
 *   - full DevTools cookie blob: "foo=1; sso=eyJ...; bar=2" → "eyJ..."
 * Returns "" if a blob is given that does not contain the named cookie.
 */
export function extractCookieValue(rawValue, cookieName) {
  return webCookieAuthRust.extractCookieValue(rawValue, cookieName);
}

/**
 * Build the `Cookie` header value for grok.com from whatever the user pasted.
 *
 * Always emits `sso=<value>`. When the pasted blob also carries the paired
 * `sso-rw` write cookie, it is forwarded too — Grok's anti-bot rejects requests
 * that send `sso` without `sso-rw`. The Cloudflare cookies `cf_clearance` and
 * `__cf_bm` are forwarded the same way when present. Like `sso-rw`, each is
 * appended only when it appears as a real cookie pair, so a bare `sso` blob
 * still produces exactly `sso=<value>`.
 */
export function buildGrokCookieHeader(rawValue) {
  return webCookieAuthRust.buildGrokCookieHeader(rawValue);
}

export function normalizeSessionCookieHeaders(rawValues, defaultCookieName) {
  return webCookieAuthRust.normalizeSessionCookieHeaders(rawValues, defaultCookieName);
}
