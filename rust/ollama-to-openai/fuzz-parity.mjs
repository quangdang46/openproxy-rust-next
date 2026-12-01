// Fuzz parity: rust index.cjs vs oracle.mjs — seeded random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const rval = (depth = 0) => {
  const r = rnd();
  if (depth > 3 || r < 0.3) return pick([null, 0, 1, -1, 2.5, "", "x", "tool_calls", "stop", "length", "max_tokens", "tool_use", true, false, "chatcmpl-1"]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(["content", "thinking", "tool_calls", "message", "done", "done_reason", "model", "id", "created", "function", "name", "arguments", "index", "role", "prompt_eval_count", "eval_count", "prompt_eval_cached_count", "ollama", "hadToolCalls", "accumulatedContent", "accumulatedThinking", "usage", "a", "b"])] = rval(depth + 1);
  return o;
};
const rstate = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, 5, "s", true, false]);
  // Array states excluded: named-prop mutations can't cross the JSON wire
  // (adapter delegates them to the preserved original; recorded diff covers
  // the JSON-visible behavior).
  const o = {};
  if (rnd() < 0.5) o.ollama = pick([null, 0, 5, "s", {}, { id: "i", created: 9, model: "m" }, { id: "i" }]);
  if (rnd() < 0.3) o.model = pick(["sm", 5, null]);
  if (rnd() < 0.3) o.hadToolCalls = pick([true, 1, "x", 0]);
  if (rnd() < 0.3) o.accumulatedContent = pick(["p", 5, {}, [1], null]);
  if (rnd() < 0.3) o.accumulatedThinking = pick(["pt", 7, null]);
  if (rnd() < 0.2) o.extra = rval(2);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: 0 }, { now: -1 }, { now: 1.5 }, { now: "x" }, { now: null }, {}, null, 5, "s", []]);

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const isBody = rnd() < 0.3;
  const fn = isBody ? "ollamaBodyToOpenAI" : "ollamaToOpenAIResponse";
  const args = isBody ? [rval(), rent()] : [rval(), rstate(), rent()];
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (e) { gerr = e; }
  try { want = oracle[fn](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 10) fails.push({ args: JSON.stringify(args).slice(0, 200), gerr: String(gerr?.message ?? "").slice(0, 120), werr: String(werr?.message ?? "").slice(0, 120), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
