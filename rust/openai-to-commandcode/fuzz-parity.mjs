// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// Contract: openaiToCommandCodeRequest(model, body, stream, credentials, entropy)
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

const N = 20000;
let seed = 0x9c0d3e;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const roles = ["user", "assistant", "system", "tool", "developer", "", 5, null, undefined];
const types = ["text", "image_url", "image", "tool-call", "tool-result", "function", 5, null, undefined];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "data:image/png;base64,QQ==", "data:x;base64,", 10n];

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
  const keys = ["role", "content", "type", "text", "image", "image_url", "source", "mimeType", "media_type", "tool_calls", "tool_call_id", "name", "id", "function", "arguments", "input", "is_error", "status", "reasoning_content", "thought", "reasoning", "messages", "tools", "input_schema", "parameters", "description", "max_tokens", "max_output_tokens", "temperature", "top_p", "reasoning_effort", "output_config", "effort", "data", "url"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function msg() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  if (rnd() % 3) m.content = rnd() % 2 ? rv(2) : pick(["hi", "", [{ type: pick(types), text: pick(scalars) }]]);
  if (rnd() % 5 === 0) m.tool_calls = rnd() % 3 ? rv(2) : [{ id: pick(scalars), function: { name: pick(scalars), arguments: pick(scalars) } }];
  if (rnd() % 5 === 0) m.tool_call_id = pick(scalars);
  if (rnd() % 6 === 0) m.name = pick(scalars);
  if (rnd() % 6 === 0) m.is_error = pick(scalars);
  if (rnd() % 6 === 0) m.status = pick(scalars);
  if (rnd() % 6 === 0) m.reasoning_content = pick(scalars);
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
  for (const k of ["tools", "max_tokens", "max_output_tokens", "temperature", "top_p", "reasoning_effort", "output_config", "reasoning", "custom"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

function cred() {
  const r = rnd() % 6;
  if (r === 0) return null;
  if (r === 1) return undefined;
  if (r === 2) return pick(["s", 5, true]);
  const c = {};
  if (rnd() % 2) c._clientSessionId = pick(scalars.concat(["sess", {}]));
  if (rnd() % 4 === 0) c.other = rv(1);
  return c;
}

function entropy() {
  const r = rnd() % 8;
  if (r === 0) return pick([null, undefined, 5, "s", {}]);
  const e = {};
  if (rnd() % 8) e.now = pick([1767225600000, 0, -62167219200000, 951782400000, NaN, Infinity, 253402300800000, pick(scalars)]);
  if (rnd() % 3) e.uuid = pick(["123e4567-e89b-42d3-a456-426614174000", "u", 5, null, undefined]);
  if (rnd() % 3) e.cwd = pick(["/work/repo", "C:\\x", "", 5, null]);
  if (rnd() % 3) e.platform = pick(["linux", "win32", "darwin", 5, null]);
  return e;
}

const J = (v) => JSON.stringify(v, (k, x) => (typeof x === "bigint" ? x.toString() + "n" : x === undefined ? "__undef__" : x));
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const model = pick(["m", "gpt-4", 5, null, undefined, ""]);
  const b = pick([body(), rv(3), null, "str", 5, [], "abc"]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  const c = cred();
  const e = entropy();
  let got, want, gerr, werr;
  try { got = rust.openaiToCommandCodeRequest(model, b, stream, c, e); if (got && typeof got === "object") got = revive(got); } catch (err) { gerr = err; }
  try { want = oracle.openaiToCommandCodeRequest(model, b, stream, c, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err2) {
    fail++;
    if (fails.length < 8) {
      fails.push([model, b, stream, c, e, got ?? String(gerr), want ?? String(werr)]);
    }
  }
}
for (const [model, b, stream, c, e, got, want] of fails) {
  console.log("FAIL", J([model, b, stream, c, e]).slice(0, 300));
  console.log("  got :", J(got).slice(0, 300));
  console.log("  want:", J(want).slice(0, 300));
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
