// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x51f15e;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const roles = ["user", "assistant", "system", "tool", "developer", "", 5, null];
const types = ["text", "image_url", "tool_use", "tool_result", "image", "function", 5, null, undefined];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", 10n];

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
  const keys = ["role", "content", "type", "text", "tool_calls", "tool_call_id", "name", "id", "function", "arguments", "input", "tool_use_id", "messages", "user", "metadata", "tool_choice", "stream_options", "system", "temperature", "max_tokens", "length", "parts", "image_url"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function msg() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  if (rnd() % 3) m.content = rnd() % 2 ? rv(2) : pick(["hi", "", [{ type: pick(types), text: pick(scalars) }]]);
  if (rnd() % 5 === 0) m.tool_calls = rnd() % 3 ? rv(2) : [{ id: pick(scalars), function: { name: pick(scalars) } }];
  if (rnd() % 5 === 0) m.tool_call_id = pick(scalars);
  if (rnd() % 5 === 0) m.name = pick(scalars);
  return m;
}

function body() {
  const b = {};
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 5, ms = [];
    for (let i = 0; i < n; i++) ms.push(rnd() % 8 === 0 ? rv(2) : msg());
    b.messages = rnd() % 12 === 0 ? pick(["abc", 5, { length: rnd() % 3 }, null, rv(1)]) : ms;
  } else {
    b.messages = pick([rv(2), "str", 7, null]);
  }
  for (const k of ["user", "metadata", "tool_choice", "stream_options", "system", "temperature", "max_tokens", "custom"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const model = pick(["m", "gpt-4", 5, null, undefined, ""]);
  const b = pick([body(), rv(3), null, "str", 5, [], "abc"]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  const cred = pick([{}, null, { token: "x" }, "s"]);
  let got, want, gerr, werr;
  try { got = rust.openaiToCursorRequest(model, b, stream, cred); } catch (e) { gerr = e; }
  try { want = oracle.openaiToCursorRequest(model, b, stream, cred); } catch (e) { werr = e; }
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
      console.log("FAIL", JSON.stringify([model, b, stream, cred]).slice(0, 300));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
