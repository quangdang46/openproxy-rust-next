// Shared helpers for image provider adapters
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustImageProviders = require("../../../../../rust/image-providers/index.cjs");

export const POLL_INTERVAL_MS = 1500;
export const POLL_TIMEOUT_MS = 120000;

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Map OpenAI size to provider-specific aspect ratio
// Rust port: rust/image-providers. The JS body is disabled; Rust errors propagate.
export function sizeToAspectRatio(size) {
  return rustImageProviders.sizeToAspectRatio(size);
}

// Fetch URL → base64 (for providers returning image URLs)
export async function urlToBase64(url) {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`Failed to fetch image: ${res.status}`);
  const buf = await res.arrayBuffer();
  return Buffer.from(buf).toString("base64");
}

export function nowSec() {
  return Math.floor(Date.now() / 1000);
}
