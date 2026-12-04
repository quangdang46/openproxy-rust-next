import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSharedUtils = require("../../../../../rust/shared-utils/index.cjs");

// Rust port: rust/shared-utils. The JS bodies are disabled; Rust errors propagate.
export function getStatusVariant(isActive, effectiveStatus) {
  return rustSharedUtils.getStatusVariant(isActive, effectiveStatus);
}

/**
 * Identify providers that have connections configured, but ALL of them are deactivated (isActive === false).
 * Providers with 0 connections (e.g. keyless local nodes) are NOT considered deactivated.
 * @param {Array<{provider: string, isActive?: boolean}>} connections
 * @returns {Set<string>} Set of deactivated provider IDs
 */
export function getDeactivatedProviderIds(connections) {
  return rustSharedUtils.getDeactivatedProviderIds(connections);
}
