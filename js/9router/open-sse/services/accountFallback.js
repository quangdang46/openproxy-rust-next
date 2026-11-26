import { createRequire } from "node:module";

// All 14 function exports are ported to Rust (rust/account-fallback).
// `MODEL_LOCK_PREFIX`/`MODEL_LOCK_ALL` stay JS-side literals. Time-dependent
// exports take a trailing `now` (epoch ms) injected via `Date.now()`.
const require = createRequire(import.meta.url);
const rustAF = require("../../../../rust/account-fallback/index.cjs");

// The port reports V8-style "TypeError: …"/"RangeError: …" reasons; restore the class.
function callRust(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    if (typeof e?.message === "string") {
      for (const [prefix, Ctor] of [["TypeError: ", TypeError], ["RangeError: ", RangeError]]) {
        if (e.message.startsWith(prefix)) {
          const t = new Ctor(e.message.slice(prefix.length));
          t.stack = e.stack;
          throw t;
        }
      }
    }
    throw e;
  }
}

/**
 * Calculate exponential backoff cooldown for rate limits (429)
 * Level 1: 1s, Level 2: 2s, Level 3: 4s... → max 4 min
 * @param {number} backoffLevel - Current backoff level
 * @returns {number} Cooldown in milliseconds
 */
export function getQuotaCooldown(backoffLevel = 0) {
  return callRust(rustAF.getQuotaCooldown, backoffLevel);
}

/**
 * Check if error should trigger account fallback (switch to next account)
 * Config-driven: matches ERROR_RULES top-to-bottom (text rules first, then status)
 * @param {number} status - HTTP status code
 * @param {string} errorText - Error message text
 * @param {number} backoffLevel - Current backoff level for exponential backoff
 * @returns {{ shouldFallback: boolean, cooldownMs: number, newBackoffLevel?: number, requestScoped?: boolean }}
 *
 * `shouldFallback` answers "is the CREDENTIAL at fault?" (account rotation).
 * `requestScoped` answers "is the REQUEST itself what this member rejected?"
 * (combo rotation). They are different questions: a context overflow or a
 * validation 400 means the credential is healthy but this member cannot serve
 * this request, so combo rotation must still try the next member.
 */
export function checkFallbackError(status, errorText, backoffLevel = 0, provider = null) {
  return callRust(rustAF.checkFallbackError, status, errorText, backoffLevel, provider);
}

/**
 * Check if account is currently unavailable (cooldown not expired)
 */
export function isAccountUnavailable(unavailableUntil) {
  return callRust(rustAF.isAccountUnavailable, unavailableUntil, Date.now());
}

/**
 * Calculate unavailable until timestamp
 */
export function getUnavailableUntil(cooldownMs) {
  return callRust(rustAF.getUnavailableUntil, cooldownMs, Date.now());
}

/**
 * Get the earliest rateLimitedUntil from a list of accounts
 * @param {Array} accounts - Array of account objects with rateLimitedUntil
 * @returns {string|null} Earliest rateLimitedUntil ISO string, or null
 */
export function getEarliestRateLimitedUntil(accounts) {
  return callRust(rustAF.getEarliestRateLimitedUntil, accounts, Date.now());
}

/**
 * Format rateLimitedUntil to human-readable "reset after Xm Ys"
 * @param {string} rateLimitedUntil - ISO timestamp
 * @returns {string} e.g. "reset after 2m 30s"
 */
export function formatRetryAfter(rateLimitedUntil) {
  return callRust(rustAF.formatRetryAfter, rateLimitedUntil, Date.now());
}

/** Prefix for model lock flat fields on connection record */
export const MODEL_LOCK_PREFIX = "modelLock_";

/** Special key used when no model is known (account-level lock) */
export const MODEL_LOCK_ALL = `${MODEL_LOCK_PREFIX}__all`;

/** Build the flat field key for a model lock */
export function getModelLockKey(model) {
  return callRust(rustAF.getModelLockKey, model);
}

/**
 * Check if a model lock on a connection is still active.
 * Reads flat field `modelLock_${model}` (or `modelLock___all` when model=null).
 */
export function isModelLockActive(connection, model) {
  return callRust(rustAF.isModelLockActive, connection, model, Date.now());
}

/**
 * Get earliest active model lock expiry across all modelLock_* fields.
 * Used for UI cooldown display.
 */
export function getEarliestModelLockUntil(connection) {
  return callRust(rustAF.getEarliestModelLockUntil, connection, Date.now());
}

/**
 * Build update object to set a model lock on a connection.
 */
export function buildModelLockUpdate(model, cooldownMs) {
  return callRust(rustAF.buildModelLockUpdate, model, cooldownMs, Date.now());
}

/**
 * Build update object to clear all model locks on a connection.
 */
export function buildClearModelLocksUpdate(connection) {
  return callRust(rustAF.buildClearModelLocksUpdate, connection);
}

/**
 * Filter available accounts (not in cooldown)
 */
export function filterAvailableAccounts(accounts, excludeId = null) {
  return callRust(rustAF.filterAvailableAccounts, accounts, excludeId, Date.now());
}

/**
 * Reset account state when request succeeds
 * Clears cooldown and resets backoff level to 0
 * @param {object} account - Account object
 * @returns {object} Updated account with reset state
 */
export function resetAccountState(account) {
  return callRust(rustAF.resetAccountState, account);
}

/**
 * Apply error state to account
 * @param {object} account - Account object
 * @param {number} status - HTTP status code
 * @param {string} errorText - Error message
 * @returns {object} Updated account with error state
 */
export function applyErrorState(account, status, errorText) {
  return callRust(rustAF.applyErrorState, account, status, errorText, Date.now());
}
