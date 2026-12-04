import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOpenSseConfig = require("../../../../rust/open-sse-config/index.cjs");

// Barrel: PROVIDERS now built from providers/registry (transport co-located with models)
import { PROVIDERS } from "../providers/index.js";
export { PROVIDERS, PROVIDER_OAUTH } from "../providers/index.js";

export const OLLAMA_LOCAL_DEFAULT_HOST = "http://localhost:11434";

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveOllamaLocalHost(credentials) {
  return rustOpenSseConfig.resolveOllamaLocalHost(credentials);
}

// Region URLs single-source from registry xiaomi-tokenplan.transport
export const XIAOMI_TOKENPLAN_REGIONS = PROVIDERS["xiaomi-tokenplan"]?.regions || {};
export const XIAOMI_TOKENPLAN_DEFAULT_REGION = PROVIDERS["xiaomi-tokenplan"]?.defaultRegion;

// Rust port: rust/open-sse-config. The JS body is disabled; Rust errors propagate.
export function resolveXiaomiTokenplanBaseUrl(credentials) {
  return rustOpenSseConfig.resolveXiaomiTokenplanBaseUrl(credentials);
}
