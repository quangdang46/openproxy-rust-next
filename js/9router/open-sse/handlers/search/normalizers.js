/**
 * Search Response Normalizers
 *
 * Each normalizer maps a provider-specific response into the unified SearchResult shape.
 */

import rustSearchHandlers from "../../../rust-runtime/search-handlers.js"

/**
 * Dispatch to the appropriate normalizer based on providerId.
 * @returns {{results: Array, totalResults: number|null, pagination?: object}}
 */
// Rust port: rust/search-handlers (all 14 provider normalizers + dispatcher).
// The JS bodies are disabled; Rust errors propagate.
export function normalizeSearchResponse(...args) {
  return rustSearchHandlers.normalizeSearchResponse(...args);
}
