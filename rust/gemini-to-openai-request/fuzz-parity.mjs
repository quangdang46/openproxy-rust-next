// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, -Infinity, "", "s", "text", "user", "model", "system", "tool", 10n, {}, []];
function rv(depth) {
  if (depth <= 0) return pick(scalars);
  const r = rnd() % 10;
  if (r < 3) return pick(scalars);
  if (r < 6) {
    const n = rnd() % 4;
    const a = [];
    for (let i = 0; i < n; i++) a.push(rv(depth - 1));
    return a;
  }
  const o = {};
  const keys = ["role", "parts", "text", "inlineData", "mimeType", "data", "functionCall", "name", "args", "id", "functionResponse", "response", "result", "contents", "tools", "functionDeclarations", "description", "parameters", "generationConfig", "maxOutputTokens", "temperature", "topP", "systemInstruction", "type", "properties"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function body() {
  const b = {};
  if (rnd() % 3 === 0) b.generationConfig = rv(2);
  if (rnd() % 3 === 0) b.systemInstruction = rv(2);
  if (rnd() % 2 === 0) b.contents = rv(3);
  if (rnd() % 2 === 0) b.tools = rv(3);
  return b;
}

let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const model = pick(["m", "gpt-4", 5, null, undefined, ""]);
  const b = pick([body(), rv(3), null, "str", 5, []]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  let got, want, gerr, werr;
  try { got = rust.geminiToOpenAIRequest(model, b, stream); } catch (e) { gerr = e; }
  try { want = oracle.geminiToOpenAIRequest(model, b, stream); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    if (fail < 10) {
      fail++;
      console.log("FAIL", JSON.stringify([model, b, stream]).slice(0, 300));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
