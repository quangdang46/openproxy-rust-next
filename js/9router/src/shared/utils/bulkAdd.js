import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSharedUtils = require("../../../../../rust/shared-utils/index.cjs");

// Bulk-add API-key planner.
//
// Background: the backend upserts apikey connections BY NAME
// (src/lib/db/repos/connectionsRepo.js ~L144: existing = all.find(c =>
// c.authType === "apikey" && c.name === data.name)). A colliding name
// overwrites an existing key instead of inserting a new one. Bulk-add used to
// derive "<base> <lineIndex>" from the paste position, blind to existing
// names, so re-adding keys often silently replaced earlier ones.
//
// This planner gap-fills the smallest free "<base> <n>" against both existing
// connection names and names already assigned earlier in the same batch, so a
// generated name is never reused and the backend always inserts.
//
// ponytail: only numeric-suffix collision is handled. A user who manually
// types an exact existing non-numbered custom name (no index) will still hit
// the backend upsert — but bulk auto-naming always appends " <n>", so this
// path is unreachable from the bulk modal. Upgrade path: a backend
// "skip-if-exists" flag on POST /api/providers if single-add ever needs it.

/**
 * Parse one pipe-separated bulk line into { baseName, apiKey, providerSpecificData? }.
 * @param {string} line
 * @param {{isCloudflareAi?: boolean}} [opts]
 * @returns {{baseName: string, apiKey: string, providerSpecificData?: object}|null}
 */
/**
 * Plan a bulk add: parse lines, assign collision-free "<base> <n>" names.
 *
 * @param {string[]} lines raw paste lines
 * @param {string[]|null|undefined} existingNames connection names already saved
 * @param {{isCloudflareAi?: boolean}} [opts]
 * @returns {{name: string, apiKey: string, skipped: boolean, providerSpecificData?: object}[]}
 */
// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function planBulkAdd(lines, existingNames, opts = {}) {
  return rustSharedUtils.planBulkAdd(lines, existingNames, opts);
}
