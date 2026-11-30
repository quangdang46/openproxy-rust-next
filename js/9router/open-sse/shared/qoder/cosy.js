// Qoder COSY (hybrid RSA+AES+MD5) request signing.
//
// All three exports are ported to Rust (rust/qoder-cosy): AES-128-CBC
// payload encryption, RSA-PKCS1v15 key wrap, MD5 signature, and the Cosy-*
// header set. Rust errors propagate — no fallback to the old JS logic.
//
// The original source is preserved at ./.cosy.orig.js (used as the parity
// oracle together with rust/qoder-cosy/oracle.mjs, which pins the three
// nondeterminism sources — uuidv4, Date.now, RSA padding — for recording).

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rustQoderCosy = require("../../../../../rust/qoder-cosy/index.cjs");

/** Generate a fresh machine UUID (persisted on the connection record). */
export function generateMachineId() {
  return rustQoderCosy.generateMachineId();
}

/** Machine id derived deterministically from the Qoder user id. */
export function deriveMachineId(seed) {
  return rustQoderCosy.deriveMachineId(seed);
}

/**
 * Build the full Cosy-* header set for a single Qoder request.
 * @param {Buffer|Uint8Array|string} body  The exact bytes that will be sent.
 * @param {string} requestUrl              Full request URL (used for sigPath).
 * @param {object} creds
 * @param {string} creds.userId            Stable Qoder user id.
 * @param {string} creds.authToken         Device access token (`dt-...`).
 * @param {string} [creds.name]            Display name (optional).
 * @param {string} [creds.email]           Email (optional, can be empty).
 * @param {string} [creds.machineId]       Persisted machine UUID.
 * @returns {Record<string, string>} Header map ready to merge onto fetch().
 */
export function buildCosyHeaders(body, requestUrl, creds) {
  return rustQoderCosy.buildCosyHeaders(body, requestUrl, creds);
}
