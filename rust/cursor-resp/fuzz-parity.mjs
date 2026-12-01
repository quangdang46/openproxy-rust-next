// Fuzz parity: random args through index.cjs vs the preserved original.
// (The JS adapter's wireSafe gate is covered by consumer tests; symbol/
// function args are wire-unencodable and excluded here.)
import assert from "node:assert/strict";
import * as orig from "../../js/9router/open-sse/translator/response/.cursor-to-openai.orig.js";
import * as adp from "./index.cjs";

let seed = 0x9E3779B9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

const SCALARS = [
  undefined, null, true, false, 0, -0, 1, -1, 1.5, NaN, Infinity, -Infinity,
  "", " ", "x", "chat.completion.chunk", "chat.completion", "0",
  {}, [], [1, 2], [null], { a: 1 }, { object: "chat.completion.chunk" },
  { choices: [1] }, { object: "chat.completion", choices: [] },
  0n, 5n, -3n, new Date(0), new Date("invalid"),
  new Uint8Array([1]), Buffer.from("x"), new Map(), new Set([1]),
  // no Symbol/function here: wire-unencodable, adapter-delegated
];

const rScalar = () => {
  const r = rand();
  if (r < 0.7) return pick(SCALARS);
  if (r < 0.85) return String(ri(100));
  // nested chunk-like objects
  return {
    object: pick(["chat.completion.chunk", "chat.completion", "other", 5, null]),
    choices: rand() < 0.5 ? [rScalar()] : rScalar(),
    ...(rand() < 0.3 ? { extra: rScalar() } : {}),
  };
};

// deepStrictEqual treats two Invalid Dates as different (NaN time);
// normalize Dates recursively so value-equality is what is compared.
const norm = (v) => v instanceof Date
  ? (Number.isNaN(v.getTime()) ? "[Invalid Date]" : `d:${v.getTime()}`)
  : Array.isArray(v) ? v.map(norm)
  : v !== null && typeof v === "object" && (Object.getPrototypeOf(v) === Object.prototype || Object.getPrototypeOf(v) === null)
    ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]))
    : v;
const valEq = (a, b) => {
  try { assert.deepStrictEqual(norm(a), norm(b)); return true; }
  catch { return false; }
};

const call = (m, args) => {
  try { return { ok: true, v: m.cursorToOpenAIResponse(...args) }; }
  catch (e) { return { ok: false, e: String(e && e.message || e) }; }
};

const N = parseInt(process.argv[2] || "20000", 10);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const args = rand() < 0.8 ? [rScalar()] : [rScalar(), rScalar()];
  const a = call(adp, args);
  const o = call(orig, args);
  let ok;
  if (a.ok !== o.ok) ok = false;
  else if (!a.ok) ok = a.e === o.e || a.e.split(":")[0] === o.e.split(":")[0];
  else {
    ok = valEq(a.v, o.v);
  }
  if (ok) pass++;
  else { fail++; if (fails.length < 10) fails.push({ args: JSON.stringify(args, (k, v) => typeof v === "bigint" ? `${v}n` : v)?.slice(0, 250), got: a, want: o }); }
}
console.log(`fuzz-parity: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
