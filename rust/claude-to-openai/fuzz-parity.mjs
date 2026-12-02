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
const blockTypes = ["text", "image", "tool_use", "tool_result", "weird", 5, null, undefined];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", "x-anthropic-billing-header: h\nreal", 10n, {}, []];
const efforts = ["low", "high", "max", "", 5, null, undefined];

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
  const keys = ["role", "content", "type", "text", "source", "media_type", "data", "tool_use_id", "input", "id", "name", "cache_control", "messages", "system", "tools", "tool_choice", "max_tokens", "temperature", "thinking", "budget_tokens", "reasoning", "reasoning_effort", "output_config", "effort", "preserveCacheControl"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function imageSource() {
  const r = rnd() % 4;
  if (r === 0) return { type: "base64", media_type: pick(["image/png", "image/jpeg", 5, null, ""]), data: pick(scalars) };
  if (r === 1) return pick([null, 5, "s", { type: "url" }, { type: "base64" }]);
  return rv(1);
}

function block() {
  const t = pick(blockTypes);
  const b = { type: t };
  switch (t) {
    case "text":
      b.text = pick(scalars);
      if (rnd() % 3 === 0) b.cache_control = pick([{ type: "ephemeral" }, 1, null, "x"]);
      break;
    case "image":
      b.source = imageSource();
      break;
    case "tool_use":
      b.id = pick(scalars); b.name = pick(scalars); b.input = rnd() % 3 ? rv(2) : pick([null, {}, { a: 1 }, "s", 5]);
      break;
    case "tool_result":
      b.tool_use_id = pick(scalars);
      b.content = rnd() % 3 === 0 ? pick(["done", "", 42, null, { a: 1 }])
        : Array.from({ length: rnd() % 4 }, () => blockInner());
      break;
    default:
      if (rnd() % 2) b.text = pick(scalars);
  }
  return b;
}
function blockInner() {
  const t = pick(["text", "image", "other", 5, null]);
  const b = { type: t };
  if (t === "text") b.text = pick(scalars);
  if (t === "image") b.source = imageSource();
  return b;
}

function msg() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  const r = rnd() % 10;
  if (r < 4) m.content = pick(["hi", "", "sys text", pick(scalars)]);
  else if (r < 8) {
    m.content = Array.from({ length: rnd() % 5 }, () => block());
  } else m.content = rv(2);
  return m;
}

function systemVal() {
  const r = rnd() % 10;
  if (r < 4) return pick(["sys", "", "x-anthropic-billing-header: s\nreal", pick(scalars)]);
  if (r < 8) {
    return Array.from({ length: rnd() % 4 }, () => {
      const s = {};
      if (rnd() % 4) s.text = pick(scalars);
      if (rnd() % 3 === 0) s.cache_control = pick([{ type: "ephemeral" }, 1, null]);
      return s;
    });
  }
  return rv(2);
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
  if (rnd() % 3 === 0) b.system = systemVal();
  if (rnd() % 4 === 0) b.max_tokens = pick([0, 1, 100, 31999, 32000, 40000, 64000, 64001, 70000, "50", true, null, 10n, rv(1)]);
  if (rnd() % 3 === 0) b.temperature = pick(scalars);
  if (rnd() % 5 === 0) b.thinking = pick([{ budget_tokens: pick([0, 1000, 50000, "x", null]) }, null, 5, "s"]);
  if (rnd() % 4 === 0) b.tools = pick([[], [{ name: pick(scalars), description: pick(scalars), input_schema: rv(1) }], "x", rv(2), [null, 5, {}]]);
  if (rnd() % 4 === 0) b.tool_choice = pick(["auto", "none", "any", "", { type: pick(["auto", "any", "tool", "other", 5]) , name: pick(scalars) }, 5, null]);
  if (rnd() % 5 === 0) b.reasoning_effort = pick(efforts);
  if (rnd() % 5 === 0) b.output_config = pick([{ effort: pick(efforts) }, null, 5, "s"]);
  if (rnd() % 5 === 0) b.reasoning = pick([{ effort: pick(efforts), other: rv(1) }, "str", 5, null]);
  return b;
}

function opts() {
  const r = rnd() % 12;
  if (r === 0) return undefined;
  if (r === 1) return null;
  if (r === 2) return {};
  if (r === 3) return { preserveCacheControl: true };
  if (r === 4) return { preserveCacheControl: pick([1, "x", null, 0]) };
  return pick([5, "s", [], rv(1)]);
}

let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const model = pick(["claude-3", "m", 5, null, undefined, ""]);
  const b = pick([body(), rv(3), null, "str", 5, [], "abc"]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  const cred = pick([{}, null, "k", { apiKey: "x" }]);
  const o = opts();
  const args = o === undefined && rnd() % 4 === 0 ? [model, b, stream, cred] : [model, b, stream, cred, o];
  let got, want, gerr, werr;
  try { got = rust.claudeToOpenAIRequest(...args); } catch (e) { gerr = e; }
  try { want = oracle.claudeToOpenAIRequest(...args); } catch (e) { werr = e; }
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
      console.log("FAIL", JSON.stringify(args).slice(0, 400));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 400));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 400));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
