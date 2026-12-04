/**
 * gRPC-web frame decoder for xAI GetGrokCreditsConfig
 * (grok_api_v2.GrokBuildBilling/GetGrokCreditsConfig).
 *
 * Real response shape (live capture 2026-07-20):
 *   top-level field 1 (length-delimited) — nested credits info
 *     subfield 1  (fixed32 float)            — usage ratio 0..1
 *     subfield 5  (Timestamp{seconds,nanos}) — credit-pool reset time
 *
 * Fail-open: any malformed buffer returns null, never throws.
 *
 * Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
 */

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustUsageServices = require("../../../../../rust/usage-services/index.cjs");

/**
 * Validate a gRPC-web frame header at `offset`.
 * @returns {{ flag: number, payloadStart: number, payloadLength: number } | null}
 */
export function probeFrameHeader(buffer, offset = 0) {
  return rustUsageServices.probeFrameHeader(buffer, offset);
}

/**
 * Decode GetGrokCreditsConfig response → `{ percentUsed: 0-100, resetAt }` or null.
 * @param {Buffer} buffer
 * @returns {{ percentUsed: number, resetAt: string|null } | null}
 */
export function decodeGrokCreditsFrame(buffer) {
  return rustUsageServices.decodeGrokCreditsFrame(buffer);
}
