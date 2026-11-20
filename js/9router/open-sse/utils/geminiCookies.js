import geminiCookiesRust from "../../../../rust/gemini-cookies/index.cjs";

/** Normalize a pasted Gemini cookie header, bare PSID, or browser-export JSON. */
export function normalizeGeminiCookieInput(raw, cookieName = "__Secure-1PSID") {
  return geminiCookiesRust.normalizeGeminiCookieInput(raw, cookieName);
}

/**
 * Normalize a pasted Gemini credential for the connection test and make sure it
 * actually carries a non-empty `__Secure-1PSID` cookie. Strips a pasted `Cookie:`
 * header prefix. Returns `null` when no PSID is present so callers can reject
 * before any network call.
 */
export function normalizeGeminiValidationCookie(raw) {
  return geminiCookiesRust.normalizeGeminiValidationCookie(raw);
}
