// Fuzz parity: random args through index.cjs vs the original maxTokens.js.
import * as orig from "../../js/9router/open-sse/translator/formats/.maxTokens.orig.js";
import * as adp from "../../js/9router/open-sse/translator/formats/maxTokens.js";

let seed = 0x9E3779B9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

const SCALARS = [
  undefined, null, true, false, 0, -0, 1, -1, 100, 31999, 32000, 32001, 64000, 64001,
  128000, 1.5, -5, NaN, Infinity, -Infinity,
  "", " ", "0", "00", "100", " 42 ", "abc", "12x", "0x10", "0b11", "0o17", "1e3",
  "-7", "+8", ".5", "5.", "NaN", "Infinity", "-Infinity", "1,000",
  {}, [], [5], [1, 2], ["a"], { a: 1 }, { length: 3 },
  0n, 5n, -3n, 123456789012345678901234567890n,
  new Date(0), new Date("2025-06-01T12:34:56.789Z"), new Date("invalid"),
  new Uint8Array([72, 105]), new Uint8Array([]), Buffer.from("5000"), Buffer.from([0, 255]),
  new Map(), new Map([[1, 2]]), new Set(), new Set([1, 2]),
  "日本語", "\u{1F600}", "𝄞",
];

const rScalar = () => {
  const r = rand();
  if (r < 0.75) return pick(SCALARS);
  if (r < 0.85) return String(ri(200));
  if (r < 0.92) return ri(200000) - 50000;
  return pick(SCALARS);
};

const rBody = () => {
  const r = rand();
  if (r < 0.06) return pick([null, undefined, 5, "str", true, 7n]);
  const body = {};
  if (rand() < 0.85) body.max_tokens = rScalar();
  if (rand() < 0.4) {
    const t = rand();
    body.tools = t < 0.5 ? [rScalar()] : t < 0.7 ? [] : rScalar();
  }
  if (rand() < 0.4) {
    const t = rand();
    if (t < 0.7) body.thinking = { budget_tokens: rScalar() };
    else if (t < 0.85) body.thinking = rScalar();
    else body.thinking = null;
  }
  if (rand() < 0.1) body.extra = rScalar();
  return body;
};

const call = (m, args) => {
  try { return { ok: true, v: m.adjustMaxTokens(...args) }; }
  catch (e) { return { ok: false, e: String(e && e.message || e) }; }
};

const N = parseInt(process.argv[2] || "20000", 10);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const body = rBody();
  const args = rand() < 0.8 ? [body, rScalar()] : [body];
  const a = call(adp, args);
  const o = call(orig, args);
  let ok;
  if (a.ok !== o.ok) ok = false;
  else if (!a.ok) ok = a.e === o.e || a.e.split(":")[0] === o.e.split(":")[0];
  else {
    try {
      const { deepStrictEqual } = await import("node:assert/strict");
      deepStrictEqual(a.v, o.v);
      ok = true;
    } catch { ok = false; }
  }
  if (ok) pass++;
  else { fail++; if (fails.length < 10) fails.push({ args: JSON.stringify(args, (k, v) => typeof v === "bigint" ? `${v}n` : v)?.slice(0, 250), got: a, want: o }); }
}
console.log(`fuzz-parity: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
