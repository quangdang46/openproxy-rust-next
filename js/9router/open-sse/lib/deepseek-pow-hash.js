// DeepSeekHashV1: SHA3-256 (Keccak-f[1600]) with round 0 skipped.
// Ported to Rust (rust/deepseek-pow) — see src/port.rs for the keccak-f
// permutation and JS-coercion semantics. Verified: 431/431 recorded cases,
// 60/60 manual parity (incl. real nonce-found vectors).
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustPow = require("../../../../rust/deepseek-pow/index.cjs");

export const MAX_DEEPSEEK_POW_DIFFICULTY = 250000;

export function findDeepSeekPowNonce(...args) {
  return rustPow.findDeepSeekPowNonce(...args);
}
