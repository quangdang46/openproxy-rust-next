import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSharedUtils = require("../../../../../rust/shared-utils/index.cjs");

// Per-API-key access control: pure helpers (no DB, no
// request objects), shared by the DB repo, the API routes and the engine.

/**
 * Normalize an allow list: keep strings only, trim, drop empties, de-duplicate
 * case-insensitively (the first spelling wins). Order is preserved.
 */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function normalizeAllowList(list) {
  return rustSharedUtils.normalizeAllowList(list);
}

/**
 * Build the access object from the two apiKeys columns.
 *
 * Fails CLOSED: the restricted flag has its own INTEGER column, so a corrupt or
 * unparsable allow list can only ever shrink what a restricted key may call
 * (to nothing); it can never turn a restricted key into an unrestricted one.
 */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function keyAccessFromColumns(restrictedCol, allowCol) {
  return rustSharedUtils.keyAccessFromColumns(restrictedCol, allowCol);
}

/** Columns to persist for an access object (already validated/normalized). */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function keyAccessToColumns(access) {
  return rustSharedUtils.keyAccessToColumns(access);
}

/**
 * Validate client input for an access update ({ restricted, allow }).
 * Rejects rather than repairs: wrong types, too many entries, overlong entries.
 * @returns {{ ok: true, value: {restricted: boolean, allow: string[]} } | { ok: false, error: string }}
 */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function validateKeyAccessInput(input) {
  return rustSharedUtils.validateKeyAccessInput(input);
}
