/**
 * Command Code request identity — mirrors buildCommandAuthHeaders() of the
 * official CLI (command-code@1.88.5). Static headers live in the provider
 * registry; this module adds the per-process / per-session ones:
 *
 *  - x-project-slug: the CLI sends slugify(process.cwd()) (@sindresorhus/slugify).
 *    9router has no client workspace, so it reports its own working dir — the
 *    same value the request body carries as config.workingDir.
 *  - x-session-id: conversation-stable id, shared with the body's threadId.
 */

import { createHash, randomUUID } from "crypto";
import { PROVIDERS } from "../config/providers.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustHeaders = require("../../../../rust/commandcode-headers/index.cjs");

/** slugify(path) with @sindresorhus/slugify defaults: "/home/u/My Project" → "home-u-my-project".
 *  Ported to Rust (rust/commandcode-headers): transliteration table + NFD +
 *  decamelize + dash normalization. */
export function slugifyPath(...args) {
  return rustHeaders.slugifyPath(...args);
}

/** Deterministic UUID-shaped id, so a stable session keeps the format upstream already accepts. */
export function toCommandCodeSessionUuid(sessionId) {
  if (!sessionId) return randomUUID();
  const h = createHash("sha256").update(String(sessionId)).digest("hex");
  const variant = ((parseInt(h[16], 16) & 0x3) | 0x8).toString(16);
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-4${h.slice(13, 16)}-${variant}${h.slice(17, 20)}-${h.slice(20, 32)}`;
}

export const COMMAND_CODE_WORKING_DIR = process.cwd();
export const COMMAND_CODE_PROJECT_SLUG = slugifyPath(COMMAND_CODE_WORKING_DIR);

export function buildCommandCodeHeaders({ apiKey, sessionId, accept } = {}) {
  const headers = {
    "Content-Type": "application/json",
    ...(PROVIDERS.commandcode?.headers || {}),
    "x-project-slug": COMMAND_CODE_PROJECT_SLUG,
    "x-session-id": sessionId || randomUUID(),
  };
  if (apiKey) headers["Authorization"] = `Bearer ${apiKey}`;
  if (accept) headers["Accept"] = accept;
  return headers;
}
