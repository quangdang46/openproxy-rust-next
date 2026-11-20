// Manual parity sweep for open-sse/lib/deepseek-pow{,-hash}.js vs the Rust port.
// Run from rust/deepseek-pow/: node parity-manual.mjs
import { createRequire } from "node:module";
import { findDeepSeekPowNonce as jsFind } from "../../js/9router/open-sse/lib/deepseek-pow-hash.js";
import { solveDeepSeekPow as jsSolve } from "../../js/9router/open-sse/lib/deepseek-pow.js";
import { _deepSeekHashV1 } from "./dsh-harness.mjs";

const require = createRequire(import.meta.url);
const rs = require("./index.cjs");

// A real solvable challenge: DeepSeekHashV1("salt_123_" + "7")
const enc = new TextEncoder();
const REAL_PREFIX = "salt_123_";
const REAL_NONCE = 7;
const digest = _deepSeekHashV1(new Uint8Array([...enc.encode(REAL_PREFIX), ...enc.encode(String(REAL_NONCE))]));
const REAL_CHALLENGE = digest.map((b) => b.toString(16).padStart(2, "0")).join("");
const REAL_CHALLENGE_UPPER = REAL_CHALLENGE.toUpperCase();

let pass = 0, fail = 0;
const fails = [];
function eq(name, jsFn, rsFn, ...args) {
  let js, rs_;
  try { js = { ok: jsFn(...args) }; } catch (e) { js = { err: `${e.name}: ${e.message}` }; }
  try { rs_ = { ok: rsFn(...args) }; } catch (e) { rs_ = { err: `${e.name}: ${e.message}` }; }
  // normalize: Rust errors come back as "Error: msg" or "TypeError: msg"; JS gives name+message
  const norm = (r) => r.ok !== undefined ? { ok: r.ok } : { err: r.err };
  const a = JSON.stringify(norm(js)), b = JSON.stringify(norm(rs_));
  // Rust Err strings look like "Error: msg" while JS is "Error: msg" — compare loosely on prefix
  if (a === b) { pass++; return; }
  // try stripping the leading "Error: "/"TypeError: " difference in rs err form
  const strip = (s) => s.replace(/^\{"err":"(Error|TypeError|RangeError): /, '{"err":"');
  if (strip(a) === strip(b)) { pass++; return; }
  fail++;
  fails.push({ name, args, js, rs: rs_ });
}
const F = jsFind, Rf = rs.findDeepSeekPowNonce;
const S = jsSolve, Rs = rs.solveDeepSeekPow;
const A = "DeepSeekHashV1";

// ---- findDeepSeekPowNonce: real nonce + difficulty edges ----
eq("real nonce d=100", F, Rf, REAL_PREFIX, REAL_CHALLENGE, 100);
eq("real nonce d=8", F, Rf, REAL_PREFIX, REAL_CHALLENGE, 8);
eq("real nonce d=7 (exclusive)", F, Rf, REAL_PREFIX, REAL_CHALLENGE, 7);
eq("real nonce d=7.5", F, Rf, REAL_PREFIX, REAL_CHALLENGE, 7.5);
eq("real nonce d='100'", F, Rf, REAL_PREFIX, REAL_CHALLENGE, "100");
eq("real nonce d=true", F, Rf, REAL_PREFIX, REAL_CHALLENGE, true);
eq("real nonce d=null", F, Rf, REAL_PREFIX, REAL_CHALLENGE, null);
eq("real nonce d='x'", F, Rf, REAL_PREFIX, REAL_CHALLENGE, "x");
eq("real nonce d=[]", F, Rf, REAL_PREFIX, REAL_CHALLENGE, []);
eq("real nonce d=NaN", F, Rf, REAL_PREFIX, REAL_CHALLENGE, NaN);
eq("real nonce d=Infinity", F, Rf, REAL_PREFIX, REAL_CHALLENGE, Infinity);
// ---- challenge coercions ----
eq("challenge upper hex", F, Rf, REAL_PREFIX, REAL_CHALLENGE_UPPER, 100);
eq("challenge array-of-chars", F, Rf, REAL_PREFIX, REAL_CHALLENGE.split(""), 100);
eq("challenge null", F, Rf, REAL_PREFIX, null, 100);
eq("challenge undefined", F, Rf, REAL_PREFIX, undefined, 100);
eq("challenge number", F, Rf, REAL_PREFIX, 12345, 100);
eq("challenge short", F, Rf, REAL_PREFIX, "abcd", 100);
eq("challenge nonhex", F, Rf, REAL_PREFIX, "z".repeat(64), 100);
eq("challenge -f byte", F, Rf, "p", "ffffffff" + "00".repeat(31), 5);
// ---- prefix coercions ----
eq("prefix emoji", F, Rf, "🔑salt_", REAL_CHALLENGE, 3);
eq("prefix number", F, Rf, 12345, REAL_CHALLENGE, 3);
eq("prefix null", F, Rf, null, REAL_CHALLENGE, 3);
eq("prefix undefined", F, Rf, undefined, REAL_CHALLENGE, 3);
eq("prefix array", F, Rf, ["a", 1, null], REAL_CHALLENGE, 3);
eq("prefix long>136", F, Rf, "x".repeat(300), REAL_CHALLENGE, 3);
eq("prefix obj", F, Rf, { a: 1 }, REAL_CHALLENGE, 3);
// ---- solveDeepSeekPow: validation branches ----
eq("solve ok", S, Rs, A, REAL_CHALLENGE, "salt", 100, 123);
eq("solve ok upper", S, Rs, A, REAL_CHALLENGE_UPPER, "salt", 100, 123);
eq("solve alg wrong", S, Rs, "wrong", REAL_CHALLENGE, "salt", 100, 123);
eq("solve alg num", S, Rs, 1, REAL_CHALLENGE, "salt", 100, 123);
eq("solve alg arr", S, Rs, ["DeepSeekHashV1"], REAL_CHALLENGE, "salt", 100, 123);
eq("solve challenge 63", S, Rs, A, REAL_CHALLENGE.slice(0, 63), "salt", 100, 123);
eq("solve challenge 65", S, Rs, A, REAL_CHALLENGE + "0", "salt", 100, 123);
eq("solve challenge nonhex", S, Rs, A, "z".repeat(64), "salt", 100, 123);
eq("solve challenge num", S, Rs, A, 123, "salt", 100, 123);
eq("solve challenge arr-join", S, Rs, A, REAL_CHALLENGE.split(""), "salt", 100, 123);
eq("solve salt num", S, Rs, A, REAL_CHALLENGE, 42, 100, 123);
eq("solve salt empty", S, Rs, A, REAL_CHALLENGE, "", 100, 123);
eq("solve salt 1024", S, Rs, A, REAL_CHALLENGE, "s".repeat(1024), 100, 123);
eq("solve salt 1025", S, Rs, A, REAL_CHALLENGE, "s".repeat(1025), 100, 123);
eq("solve salt emoji-len", S, Rs, A, REAL_CHALLENGE, "🔑".repeat(600), 100, 123);
eq("solve diff 0", S, Rs, A, REAL_CHALLENGE, "salt", 0, 123);
eq("solve diff 1", S, Rs, A, REAL_CHALLENGE, "salt", 1, 123);
eq("solve diff 250000", S, Rs, A, REAL_CHALLENGE, "salt", 250000, 123);
eq("solve diff 250001", S, Rs, A, REAL_CHALLENGE, "salt", 250001, 123);
eq("solve diff 1.5", S, Rs, A, REAL_CHALLENGE, "salt", 1.5, 123);
eq("solve diff '100'", S, Rs, A, REAL_CHALLENGE, "salt", "100", 123);
eq("solve diff 'x'", S, Rs, A, REAL_CHALLENGE, "salt", "x", 123);
eq("solve diff NaN", S, Rs, A, REAL_CHALLENGE, "salt", NaN, 123);
eq("solve diff -0", S, Rs, A, REAL_CHALLENGE, "salt", -0, 123);
eq("solve expire -1", S, Rs, A, REAL_CHALLENGE, "salt", 100, -1);
eq("solve expire 0", S, Rs, A, REAL_CHALLENGE, "salt", 100, 0);
eq("solve expire 1.5", S, Rs, A, REAL_CHALLENGE, "salt", 100, 1.5);
eq("solve expire '5'", S, Rs, A, REAL_CHALLENGE, "salt", 100, "5");
eq("solve expire null", S, Rs, A, REAL_CHALLENGE, "salt", 100, null);
eq("solve expire huge", S, Rs, A, REAL_CHALLENGE, "salt", 100, 9007199254740991);
eq("solve expire unsafe", S, Rs, A, REAL_CHALLENGE, "salt", 100, 9007199254740992);
eq("solve expire -0", S, Rs, A, REAL_CHALLENGE, "salt", 100, -0);
// salt+expire combine into prefix — verify nonce against that prefix
{
  const p2 = `s_${456}_`;
  const d2 = _deepSeekHashV1(new Uint8Array([...enc.encode(p2), ...enc.encode("3")]));
  const c2 = d2.map((b) => b.toString(16).padStart(2, "0")).join("");
  eq("solve custom prefix", S, Rs, A, c2, "s", 100, 456);
  eq("find custom prefix", F, Rf, p2, c2, 100);
}

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails.slice(0, 30)) {
  console.log("\nFAIL", f.name, JSON.stringify(f.args));
  console.log("  js:", JSON.stringify(f.js));
  console.log("  rs:", JSON.stringify(f.rs));
}
