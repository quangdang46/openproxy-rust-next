// Model capabilities — what each model can read/do beyond plain text.
//
// Rust port: rust/provider-capabilities. The data tables and resolution
// chain are disabled in JS; tables are served from the Rust crate's
// capabilities-data.json snapshot. `aggregateComboCapabilities` and
// `setCatalogSource` remain JS: the former takes a `resolveCaps` callback
// (not serializable), the latter owns the globalThis catalog slot.
// Rust errors propagate.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProviderCapabilities = require("../../../../rust/provider-capabilities/index.cjs");

const decode = (v) => v;

export const DEFAULT_CAPABILITIES = rustProviderCapabilities.DEFAULT_CAPABILITIES;
export const MODEL_CAPABILITIES = rustProviderCapabilities.MODEL_CAPABILITIES;
export const PROVIDER_CAPABILITIES = rustProviderCapabilities.PROVIDER_CAPABILITIES;
export const PATTERN_CAPABILITIES = rustProviderCapabilities.PATTERN_CAPABILITIES;

export function capabilitiesFromServiceKind(kind) {
  return rustProviderCapabilities.capabilitiesFromServiceKind(kind);
}

export function getCapabilitiesForModel(provider, model) {
  return rustProviderCapabilities.getCapabilitiesForModel(provider, model);
}

export function isGemini4Model(model) {
  return rustProviderCapabilities.isGemini4Model(model);
}

// ── JS-only surface ─────────────────────────────────────────────────
// `aggregateComboCapabilities` recurses through nested combos and accepts a
// `resolveCaps` callback — functions cannot cross the N-API boundary, so the
// orchestration stays here and delegates each leaf to the ported
// `getCapabilitiesForModel`.

/**
 * Aggregate capabilities across a combo's member models.
 * @param {string[]} comboModels
 * @param {object|null} [comboLookup]
 * @param {function|null} [resolveCaps]
 * @param {number} [_depth] internal recursion depth guard
 * @returns {object|null} full capabilities object, or null for empty input
 */
export function aggregateComboCapabilities(comboModels, comboLookup = null, resolveCaps = null, _depth = 0) {
  if (!comboModels?.length || _depth > 6) return null;
  const allCaps = comboModels.map((fullId) => {
    // Nested combo: bare name (no slash) that exists in the lookup — recurse
    if (!fullId.includes("/") && comboLookup?.[fullId]) {
      return aggregateComboCapabilities(comboLookup[fullId], comboLookup, resolveCaps, _depth + 1)
          ?? resolveCaps?.(fullId)
          ?? getCapabilitiesForModel(null, fullId);
    }
    const slash = fullId.indexOf("/");
    const provider = slash === -1 ? null : fullId.slice(0, slash);
    const model = slash === -1 ? fullId : fullId.slice(slash + 1);
    const local = getCapabilitiesForModel(provider, model);
    const override = resolveCaps?.(fullId);
    return override ? { ...local, ...override } : local;
  });
  const first = allCaps[0];
  return {
    vision:      allCaps.some((c) => c.vision),
    pdf:         allCaps.some((c) => c.pdf),
    audioInput:  allCaps.some((c) => c.audioInput),
    videoInput:  allCaps.some((c) => c.videoInput),
    imageOutput: allCaps.some((c) => c.imageOutput),
    audioOutput: allCaps.some((c) => c.audioOutput),
    search:      allCaps.some((c) => c.search),
    tools:       allCaps.every((c) => c.tools),
    reasoning:          first.reasoning,
    thinkingFormat:     first.thinkingFormat,
    thinkingCanDisable: first.thinkingCanDisable,
    thinkingRange:      first.thinkingRange,
    contextWindow: Math.min(...allCaps.map((c) => c.contextWindow)),
    maxOutput:     Math.max(...allCaps.map((c) => c.maxOutput)),
  };
}

// Catalog lookups, installed by the server at startup. Left as no-ops in the
// browser bundle, where there is no file to read.
//
// The server bundles this module into every route chunk that needs it, and each
// copy carries its own module state, so an install landing in the copy the
// startup hook imported stays invisible to the copy resolving requests. The slot
// lives on globalThis instead, and every read goes through it: caching it locally
// would keep a reader alive in other copies after setCatalogSource(null).
let catalogSource = null;

/**
 * Install the synced catalog reader (server only).
 * @param {{ getModalities: (provider: string, model: string) => object|null,
 *           getLimits: (provider: string, model: string) => object|null } | null} source
 */
export function setCatalogSource(source) {
  catalogSource = source;
  if (typeof globalThis !== "undefined") globalThis.__9rCatalogSource = source;
}
