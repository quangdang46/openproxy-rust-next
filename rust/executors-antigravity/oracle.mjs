// Deterministic oracle for open-sse/executors/antigravity.js — staged copy of
// the pure module-scope helpers (the file exports only `AntigravityExecutor`;
// class and network paths stay js_only). Deps: node:crypto createHash
// (deterministic sha256 for uuidFromSeed).
//
// `stripBlacklisted` mutates its argument in place and returns nothing — the
// exported wrapper deep-clones via JSON.parse(JSON.stringify(obj)), runs the
// verbatim helper on the clone, and returns the clone so the mutation is
// observable through the bridge.
//
// js_only (not in this oracle): buildIdeRequestId (Date.now),
// AntigravityExecutor class, transient-retry/blacklist const tables consumed
// only inside the class, AG_DECOY_TOOLS data, fetch/session plumbing.

import crypto from "crypto";

// Fields Google generateContent rejects (Claude/OpenAI/Qwen thinking fields set at body root by thinkingUnified.js)
const ANTIGRAVITY_REQUEST_BLACKLIST = [
  "output_config",
  "thinking",
  "reasoning_effort",
  "reasoning",
  "enable_thinking",
  "thinking_budget",
  "thinkingConfig",
];

// Strip blacklisted fields from an object (used for both body.request and top-level body)
function _stripBlacklisted(obj) {
  for (const key of ANTIGRAVITY_REQUEST_BLACKLIST) delete obj[key];
}

// Image generation model name patterns
const IMAGE_MODEL_PATTERNS = [
  /image/i,
  /imagen/i,
  /image-generation/i,
];

export function sanitizeFunctionName(name) {
  return _sanitizeFunctionName(name);
}
function _sanitizeFunctionName(name) {
  if (!name) return "_unknown";
  let s = name.replace(/[^a-zA-Z0-9_.:\-]/g, "_");
  if (!/^[a-zA-Z_]/.test(s)) s = "_" + s;
  return s.substring(0, 64);
}

export function stripBlacklisted(obj) {
  const clone = obj === undefined ? undefined : JSON.parse(JSON.stringify(obj));
  _stripBlacklisted(clone);
  return clone;
}

export function isImageModel(model) {
  return _isImageModel(model);
}
function _isImageModel(model) {
  if (!model) return false;
  return IMAGE_MODEL_PATTERNS.some(p => p.test(model));
}

export function parseImageConfig(model) {
  return _parseImageConfig(model);
}
function _parseImageConfig(model) {
  const config = { aspectRatio: "1:1" };
  const resMatch = model.match(/(\d+)x(\d+)$/);
  if (resMatch) {
    const w = parseInt(resMatch[1]);
    const h = parseInt(resMatch[2]);
    if (w <= 16 && h <= 16) {
      config.aspectRatio = `${w}:${h}`;
    } else {
      // Resolution like 1024x768 — derive aspect ratio
      const gcd = (a, b) => b ? gcd(b, a % b) : a;
      const d = gcd(w, h);
      config.aspectRatio = `${w/d}:${h/d}`;
    }
  }
  return config;
}

export function uuidFromSeed(seed) {
  return _uuidFromSeed(seed);
}
function _uuidFromSeed(seed) {
  const bytes = crypto.createHash("sha256").update(String(seed || "antigravity")).digest().subarray(0, 16);
  bytes[6] = (bytes[6] & 0x0f) | 0x50;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = bytes.toString("hex");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}
