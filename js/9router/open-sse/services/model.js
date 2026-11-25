// Ported to Rust (rust/model-utils). The provider-alias map is embedded in
// the crate as alias-map.json (snapshot of the REGISTRY-derived
// ALIAS_TO_PROVIDER_ID at port time — regenerate with gen-alias-map.mjs when
// the registry changes). `getModelInfoCore` stays JS-side because its
// aliases argument may be an async getter; it delegates to the ported
// primitives below.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustModel = require("../../../../rust/model-utils/index.cjs");

// The port reports V8-style "TypeError: …" reasons; restore the class.
function callRust(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    if (typeof e?.message === "string" && e.message.startsWith("TypeError:")) {
      throw new TypeError(e.message.slice("TypeError: ".length));
    }
    throw e;
  }
}

/**
 * Resolve provider alias to provider ID
 */
export function resolveProviderAlias(aliasOrId) {
  return callRust(rustModel.resolveProviderAlias, aliasOrId);
}

/**
 * Parse model string: "alias/model" or "provider/model" or just alias
 */
export function parseModel(modelStr) {
  return callRust(rustModel.parseModel, modelStr);
}

/**
 * Resolve model alias from aliases object
 * Format: { "alias": "provider/model" }
 */
export function resolveModelAliasFromMap(alias, aliases) {
  return callRust(rustModel.resolveModelAliasFromMap, alias, aliases);
}

const BUILTIN_MODEL_ALIASES = {
  "grok-build": "gcli/grok-build",
};

/**
 * Get full model info (parse or resolve)
 * @param {string} modelStr - Model string
 * @param {object|function} aliasesOrGetter - Aliases object or async function to get aliases
 */
export async function getModelInfoCore(modelStr, aliasesOrGetter) {
  const parsed = callRust(rustModel.parseModel, modelStr);

  if (!parsed.isAlias) {
    return {
      provider: parsed.provider,
      model: parsed.model,
    };
  }

  // Get aliases (from object or function)
  const aliases =
    typeof aliasesOrGetter === "function"
      ? await aliasesOrGetter()
      : aliasesOrGetter;

  // Resolve alias
  const resolved =
    callRust(rustModel.resolveModelAliasFromMap, parsed.model, aliases) ||
    callRust(rustModel.resolveModelAliasFromMap, parsed.model, BUILTIN_MODEL_ALIASES);
  if (resolved) {
    return resolved;
  }

  // Fallback: infer provider from model name prefix
  return {
    provider: callRust(rustModel.inferProviderFromModelName, parsed.model),
    model: parsed.model,
  };
}
