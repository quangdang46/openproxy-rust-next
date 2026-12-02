// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x7a9e51;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const roles = ["user", "model", "system", "", 5, null];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, -Infinity, "", "s", "text", "model", "user", "call_1", "a\nb", 10n, {}, []];
const strScalars = ["", "s", "text", "model", "user", "call_1", "a\nb", "OBJECT", "STRING"];

function rv(depth) {
  if (depth <= 0) return pick(scalars);
  const r = rnd() % 10;
  if (r < 3) return pick(scalars);
  if (r < 6) {
    const n = rnd() % 4, a = [];
    for (let i = 0; i < n; i++) a.push(rv(depth - 1));
    return a;
  }
  const o = {};
  const keys = ["role", "parts", "text", "thought", "thoughtSignature", "inlineData", "mimeType", "data", "functionCall", "functionResponse", "name", "id", "args", "response", "result", "contents", "tools", "functionDeclarations", "parameters", "properties", "items", "type", "description", "enumDescriptions", "generationConfig", "maxOutputTokens", "temperature", "topP", "topK", "thinkingConfig", "thinkingBudget", "systemInstruction", "request", "value"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function part() {
  const p = {};
  const r = rnd() % 12;
  if (r < 3) { p.text = pick([...scalars, ...strScalars]); }
  if (r < 5) { p.thought = pick([true, false, 1, "x", null]); if (rnd() % 2) p.text = pick(scalars); }
  if (r < 6) { p.thoughtSignature = pick(scalars); if (rnd() % 2) p.text = pick(scalars); }
  if (r < 7) { p.inlineData = pick([{ mimeType: pick(strScalars), data: pick(strScalars) }, rv(2), null, 5]); }
  if (r < 9) { p.functionCall = pick([{ name: pick(scalars), args: rv(2), id: pick(scalars) }, rv(2), null, 5]); }
  if (r < 11) { p.functionResponse = pick([{ name: pick(scalars), id: pick(scalars), response: rv(2) }, rv(2), null, 5]); }
  if (rnd() % 8 === 0) return rv(2);
  return p;
}

function content() {
  const c = {};
  if (rnd() % 3) c.role = pick(roles);
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 5, ps = [];
    for (let i = 0; i < n; i++) ps.push(rnd() % 8 === 0 ? rv(2) : part());
    c.parts = ps;
  } else {
    c.parts = pick([rv(2), "str", 7, null, {}]);
  }
  return c;
}

function innerReq() {
  const r = {};
  if (rnd() % 3 === 0) {
    const g = {};
    if (rnd() % 2) g.maxOutputTokens = pick(scalars);
    if (rnd() % 3 === 0) g.temperature = rv(1);
    if (rnd() % 3 === 0) g.topP = rv(1);
    if (rnd() % 3 === 0) g.topK = rv(1);
    if (rnd() % 3 === 0) g.thinkingConfig = pick([{ thinkingBudget: pick(scalars) }, rv(1), null, 5]);
    r.generationConfig = rnd() % 6 === 0 ? pick([null, 5, "s", {}]) : g;
  }
  if (rnd() % 3 === 0) r.systemInstruction = pick([rv(2), "sys", "", 5, null]);
  if (rnd() % 2 === 0) {
    const n = rnd() % 5, cs = [];
    for (let i = 0; i < n; i++) cs.push(rnd() % 8 === 0 ? rv(2) : content());
    r.contents = rnd() % 12 === 0 ? pick(["abc", 5, { length: rnd() % 3 }, null, rv(1)]) : cs;
  } else {
    r.contents = pick([rv(2), "str", 7, null]);
  }
  if (rnd() % 3 === 0) {
    const n = rnd() % 3, ts = [];
    for (let i = 0; i < n; i++) ts.push(rnd() % 6 === 0 ? rv(2) : { functionDeclarations: rnd() % 4 === 0 ? pick([rv(2), "s", 5, {}]) : [rv(3), rv(3)] });
    r.tools = rnd() % 10 === 0 ? pick(["no", 5, null]) : ts;
  }
  return r;
}

function body() {
  const r = rnd() % 10;
  if (r < 7) return { request: innerReq() };
  if (r < 9) return innerReq();
  return pick([rv(3), null, "str", 5, [], "abc"]);
}

let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const model = pick(["m", "gemini-2.5-pro", 5, null, undefined, ""]);
  const b = pick([body(), rv(3), null, "str", 5, [], "abc"]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  let got, want, gerr, werr;
  try { got = rust.antigravityToOpenAIRequest(model, b, stream); } catch (e) { gerr = e; }
  try { want = oracle.antigravityToOpenAIRequest(model, b, stream); } catch (e) { werr = e; }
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
      const ser = (v) => JSON.stringify(v, (k, x) => (typeof x === "bigint" ? `${x}n` : typeof x === "number" && Number.isNaN(x) ? "NaN" : x === Infinity ? "Inf" : x === -Infinity ? "-Inf" : x)).slice(0, 300);
      console.log("FAIL", ser([model, b, stream]));
      console.log("  got :", ser(got ?? String(gerr)));
      console.log("  want:", ser(want ?? String(werr)));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
