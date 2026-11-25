import { createHash } from "crypto";
import { createRequire } from "node:module";

import { proxyAwareFetch } from "../utils/proxyFetch.js";

// The pure normalize/URL half is ported to Rust (rust/kimchi-models).
// The catalog cache, rememberModels/metadataByModelId store, readToken/
// cacheKey (sha256), fetchKimchiCatalogRaw, resolveKimchiModels,
// getCachedKimchiModelMetadata and clearKimchiCatalog stay JS-side.
const require = createRequire(import.meta.url);
const rustKM = require("../../../../rust/kimchi-models/index.cjs");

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

export const KIMCHI_API = "https://llm.kimchi.dev";
export const KIMCHI_USER_AGENT = "kimchi/0.1.40";

const FETCH_TIMEOUT_MS = 20_000;
const CACHE_TTL_MS = 5 * 60 * 1000;
const RETRYABLE_STATUSES = new Set([429, 500, 502, 503, 504]);

/** @type {Map<string, { expiresAt: number, models: object[], rawModels: object[] }>} */
const catalogCache = new Map();
/** @type {Map<string, object>} */
const metadataByModelId = new Map();

function normalizeKimchiEndpoint(endpoint) {
  const raw = typeof endpoint === "string" ? endpoint.trim() : "";
  return (raw || KIMCHI_API).replace(/\/+$/, "");
}

export function buildKimchiModelsUrl(endpoint) {
  return callRust(rustKM.buildKimchiModelsUrl, endpoint);
}

function readToken(credentials) {
  return (
    credentials?.accessToken
    || credentials?.apiKey
    || credentials?.providerSpecificData?.apiKey
    || null
  );
}

function cacheKey(credentials, endpoint) {
  const psd = credentials?.providerSpecificData || {};
  const seed = psd.userId || psd.username || credentials?.refreshToken || readToken(credentials) || "anonymous";
  return createHash("sha256")
    .update(`kimchi:${normalizeKimchiEndpoint(endpoint)}:${seed}`)
    .digest("hex");
}

export function normalizeKimchiModel(item) {
  return callRust(rustKM.normalizeKimchiModel, item);
}

function rememberModels(models) {
  for (const model of models || []) {
    if (!model?.id) continue;
    metadataByModelId.set(model.id, model);
    metadataByModelId.set(model.id.toLowerCase(), model);
  }
}

export function getCachedKimchiModelMetadata(modelId) {
  if (typeof modelId !== "string" || modelId.trim() === "") return null;
  const raw = modelId.includes("/") ? modelId.split("/").pop() : modelId;
  return metadataByModelId.get(raw) || metadataByModelId.get(raw.toLowerCase()) || null;
}

async function fetchKimchiCatalogRaw(token, endpoint, options = {}) {
  const url = buildKimchiModelsUrl(endpoint);
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(new Error("Kimchi models fetch timeout")), FETCH_TIMEOUT_MS);
  const signal = options.signal
    ? AbortSignal.any([options.signal, controller.signal])
    : controller.signal;

  try {
    const response = await proxyAwareFetch(url, {
      method: "GET",
      headers: {
        "Accept": "application/json",
        "Authorization": `Bearer ${token}`,
        "User-Agent": KIMCHI_USER_AGENT,
      },
      cache: "no-store",
      signal,
    }, options.proxyOptions || null);

    if (!response.ok) {
      const error = new Error(`Kimchi models ${response.status}: ${response.statusText}`);
      error.status = response.status;
      error.retryable = RETRYABLE_STATUSES.has(response.status);
      throw error;
    }

    const data = await response.json();
    return Array.isArray(data?.models) ? data.models : [];
  } finally {
    clearTimeout(timeout);
  }
}

export async function resolveKimchiModels(credentials, options = {}) {
  const token = readToken(credentials);
  if (!token) return null;

  const endpoint = credentials?.providerSpecificData?.kimchiEndpoint || options.endpoint || KIMCHI_API;
  const key = cacheKey(credentials, endpoint);
  const now = Date.now();
  if (!options.forceRefresh) {
    const cached = catalogCache.get(key);
    if (cached && cached.expiresAt > now) return cached;
  }

  let rawModels;
  try {
    rawModels = await fetchKimchiCatalogRaw(token, endpoint, options);
  } catch (error) {
    options.log?.warn?.("KIMCHI_MODELS", error.message);
    return null;
  }

  const models = rawModels.map(normalizeKimchiModel).filter(Boolean);
  if (models.length === 0) return null;

  rememberModels(models);
  const entry = {
    expiresAt: Date.now() + CACHE_TTL_MS,
    models,
    rawModels,
  };
  catalogCache.set(key, entry);
  return entry;
}

export function clearKimchiCatalog() {
  catalogCache.clear();
  metadataByModelId.clear();
}
