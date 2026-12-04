// Video provider adapters.
//
// Default (no adapter) = xAI shape: raw body forwarded to {baseUrl}/{action},
// polled at {baseUrl}/{id}, upstream JSON passed through verbatim.
// A provider only needs an adapter when its wire format differs from that.
import { createRequire } from "node:module";
import openrouter from "./openrouter.js";
import vertex from "./vertex.js";

const require = createRequire(import.meta.url);
const rustVideoProviders = require("../../../../../rust/video-providers/index.cjs");

const ADAPTERS = { openrouter, vertex };

// Rust port: rust/video-providers performs the ToPropertyKey coercion + table
// lookup. Its result serializes adapter methods as markers, so a non-null Rust
// result is mapped back to the live adapter object (the bridge cannot carry
// functions). Rust errors (e.g. unconvertible property keys) propagate.
export function getVideoAdapter(provider) {
  const resolved = rustVideoProviders.getVideoAdapter(provider);
  if (resolved === null) return null;
  return ADAPTERS[provider] || null;
}
