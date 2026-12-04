// Shared Utils - Export all
export { cn } from "./cn";
export * as api from "./api";
export { getProviderIconSrc, markProviderIconMissing, resolveProviderIconId } from "./providerIcon";
export { parseSearchQuery, matchesSearch, filterModelsByQuery } from "./modelSearchFilter";

import { v4 as uuidv4 } from "uuid";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSharedUtils = require("../../../../../rust/shared-utils/index.cjs");

/**
 * Generate unique ID (UUID v4)
 * @returns {string} UUID v4 string
 */
export const generateId = uuidv4;

/**
 * Extract error code from error message (401, 429, 503...)
 * @param {string} lastError - Error message
 * @returns {string|null} Error code or null
 */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function getErrorCode(lastError) {
  return rustSharedUtils.getErrorCode(lastError);
}

/**
 * Get relative time string (e.g. "5 min ago")
 * @param {string} isoDate - ISO date string
 * @returns {string} Relative time
 */
export function getRelativeTime(isoDate) {
  if (!isoDate) return "";
  const diff = Date.now() - new Date(isoDate).getTime();
  const mins = Math.floor(diff / 60000);
  if (mins < 1) return "just now";
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

