import { refreshTokenByProvider } from "./tokenRefresh.js";
import { PROVIDER_OAUTH } from "../providers/index.js";
import rustOAuthCredMgr from "../../rust-runtime/oauth-credential-manager.js"

// Single source: codex.oauth.maxRefreshAgeMs (8 days) — proactive refresh window
export const CODEX_MAX_REFRESH_AGE_MS = PROVIDER_OAUTH["codex"]?.maxRefreshAgeMs;

const refreshLocks = new Map();

// The six pure credential helpers are ported to Rust
// (rust/oauth-credential-manager), including the PROVIDER_OAUTH lookups and
// the parseTimeMs/toExpiresAt private helpers. `withCredentialRefreshLock`
// and `refreshProviderCredentials` (refresh-lock Map + network refresh) stay
// JS.
export function getCredentialExpiryMs(credentials) {
  return rustOAuthCredMgr.getCredentialExpiryMs(credentials);
}

export function getCredentialLastRefreshMs(credentials) {
  return rustOAuthCredMgr.getCredentialLastRefreshMs(credentials);
}

export function isCodexRefreshStale(credentials, nowMs = Date.now(), maxAgeMs = CODEX_MAX_REFRESH_AGE_MS) {
  return rustOAuthCredMgr.isCodexRefreshStale(credentials, nowMs, maxAgeMs);
}

export function shouldRefreshCredentials(provider, credentials, nowMs = Date.now()) {
  return rustOAuthCredMgr.shouldRefreshCredentials(provider, credentials, nowMs);
}

export function mergeProviderSpecificData(existing, next) {
  return rustOAuthCredMgr.mergeProviderSpecificData(existing, next);
}

export function mergeRefreshedCredentials(provider, currentCredentials, refreshedCredentials, nowMs = Date.now()) {
  return rustOAuthCredMgr.mergeRefreshedCredentials(provider, currentCredentials, refreshedCredentials, nowMs);
}

function getRefreshLockKey(provider, credentials) {
  const stableId =
    credentials?.connectionId ||
    credentials?.id ||
    credentials?.email ||
    credentials?.name ||
    credentials?.refreshToken?.slice?.(-16) ||
    "default";
  return `${provider}:${stableId}`;
}

export async function withCredentialRefreshLock(provider, credentials, refreshFn) {
  const key = getRefreshLockKey(provider, credentials);
  const existing = refreshLocks.get(key);
  if (existing) return existing;

  const pending = Promise.resolve()
    .then(refreshFn)
    .finally(() => {
      refreshLocks.delete(key);
    });

  refreshLocks.set(key, pending);
  return pending;
}

export async function refreshProviderCredentials(provider, credentials, log) {
  if (!credentials) return null;

  return withCredentialRefreshLock(provider, credentials, async () => {
    const refreshed = await refreshTokenByProvider(provider, credentials, log);
    return mergeRefreshedCredentials(provider, credentials, refreshed);
  });
}
