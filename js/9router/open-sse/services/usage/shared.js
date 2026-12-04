/**
 * Shared usage helpers (cross-provider)
 */

import { proxyAwareFetch } from "../../utils/proxyFetch.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustUsageServices = require("../../../../../rust/usage-services/index.cjs");

// usage endpoints: single source from registry transport.usage
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export const U = (id) => rustUsageServices.U(id);

/**
 * Parse reset date/time to ISO string
 * Handles multiple formats: Unix timestamp (ms), ISO date string, etc.
 */
export function parseResetTime(resetValue) {
  if (!resetValue) return null;

  try {
    // If it's already a Date object
    if (resetValue instanceof Date) {
      return resetValue.toISOString();
    }

    // Unix timestamps from provider APIs may be seconds or milliseconds.
    if (typeof resetValue === 'number') {
      return new Date(resetValue < 1e12 ? resetValue * 1000 : resetValue).toISOString();
    }

    // If it's a numeric string, treat it like a Unix timestamp too.
    if (typeof resetValue === 'string') {
      if (/^\d+$/.test(resetValue)) {
        const timestamp = Number(resetValue);
        return new Date(timestamp < 1e12 ? timestamp * 1000 : timestamp).toISOString();
      }
      return new Date(resetValue).toISOString();
    }

    return null;
  } catch (error) {
    console.warn(`Failed to parse reset time: ${resetValue}`, error);
    return null;
  }
}

// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function toFiniteNumber(value, fallback = 0) {
  return rustUsageServices.toFiniteNumber(value, fallback);
}

// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function normalizeCloudCodeProjectId(project) {
  return rustUsageServices.normalizeCloudCodeProjectId(project);
}

export async function fetchWithTimeout(url, opts, ms = 10000, proxyOptions = null) {
  const controller = new AbortController();
  const timeoutId = setTimeout(() => controller.abort(), ms);
  try {
    return await proxyAwareFetch(url, { ...opts, signal: controller.signal }, proxyOptions);
  } finally {
    clearTimeout(timeoutId);
  }
}
