// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, credentials, entropy]
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
const E = { now: 1767225600000 };
let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const roles = ["user", "assistant", "system", "developer", "tool", "", 5, null];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", {}];
const itemTypes = ["message", "function_call", "function_call_output", "custom_tool_call", "custom_tool_call_output", "additional_tools", "reasoning", "input_text", "weird", null, 5];
const contentTypes = ["input_text", "output_text", "input_image", "text", "image_url", "weird"];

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
  const keys = ["role", "content", "type", "text", "name", "call_id", "id", "function", "arguments", "input", "output", "image_url", "file_id", "detail", "summary", "encrypted_content", "tools", "parameters", "description", "strict", "format", "reasoning", "reasoning_content", "reasoning_details", "reasoning_encrypted_content", "tool_calls", "tool_call_id", "instructions", "input", "messages", "max_output_tokens", "max_completion_tokens", "max_tokens", "temperature", "top_p", "service_tier", "prompt_cache_key", "include", "store", "client_metadata"];
  const n = rnd() % 6;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function respItem() {
  const it = {};
  if (rnd() % 5) it.type = pick(itemTypes);
  if (rnd() % 4) it.role = pick(roles);
  if (rnd() % 3) it.content = rnd() % 2 ? rv(2) : [{ type: pick(contentTypes), text: pick(scalars), image_url: pick(scalars), file_id: pick(scalars), detail: pick(scalars) }];
  if (rnd() % 4) it.name = pick(["fn", "cust", "", "  ", 5, null, "x".repeat(150)]);
  if (rnd() % 4) it.call_id = pick(scalars);
  if (rnd() % 4) it.arguments = pick(["{}", "args", { a: 1 }, null, 5]);
  if (rnd() % 4) it.input = rv(2);
  if (rnd() % 4) it.output = rv(2);
  if (rnd() % 6) it.summary = rv(2);
  if (rnd() % 6) it.encrypted_content = pick(["enc", "", 5, null]);
  if (rnd() % 6) it.tools = rnd() % 2 ? [rv(2), { type: "custom", name: "ct" }] : rv(1);
  return it;
}

function respBody() {
  const b = {};
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 6, items = [];
    for (let i = 0; i < n; i++) items.push(rnd() % 6 === 0 ? rv(2) : respItem());
    b.input = rnd() % 10 === 0 ? pick(["str", 5, null, ""]) : items;
  } else {
    b.input = pick([rv(2), "str", 7, null, [], ""]);
  }
  if (rnd() % 3) b.instructions = pick(["sys", "", 5, [{ text: "t" }], null]);
  if (rnd() % 4) b.tools = rnd() % 2 ? [rv(2), { type: "function", name: "rf", parameters: { type: "object" } }] : rv(1);
  for (const k of ["max_output_tokens", "max_completion_tokens", "max_tokens", "temperature", "top_p", "reasoning", "reasoning_effort", "service_tier", "prompt_cache_key", "include", "store", "client_metadata"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

function chatMsg() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  if (rnd() % 3) m.content = rnd() % 2 ? rv(2) : pick(["hi", "", [{ type: pick(contentTypes), text: pick(scalars), image_url: pick(scalars) }]]);
  if (rnd() % 5 === 0) m.tool_calls = rnd() % 3 ? rv(2) : [{ id: pick(scalars), type: "function", function: { name: pick(scalars), arguments: pick(scalars) } }];
  if (rnd() % 5 === 0) m.tool_call_id = pick(scalars);
  if (rnd() % 6) m.reasoning_content = pick(["rc", "", 5, null]);
  if (rnd() % 6) m.encrypted_content = pick(["enc", "", 5]);
  if (rnd() % 6) m.reasoning_encrypted_content = pick(["re", ""]);
  if (rnd() % 6) m.reasoning = pick([{ encrypted_content: "re3" }, "rs", 5, null]);
  if (rnd() % 6) m.reasoning_details = rv(2);
  return m;
}

function chatBody() {
  const b = {};
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 6, ms = [];
    for (let i = 0; i < n; i++) ms.push(rnd() % 8 === 0 ? rv(2) : chatMsg());
    b.messages = ms;
  } else {
    b.messages = pick([rv(2), "str", 7, null, []]);
  }
  if (rnd() % 10 === 0) b.input = rv(2); // passthrough branch trigger
  if (rnd() % 4) b.tools = rnd() % 2 ? [rv(2), { type: "function", function: { name: "f", parameters: { type: "object" } } }] : rv(1);
  for (const k of ["temperature", "max_output_tokens", "max_completion_tokens", "max_tokens", "top_p", "reasoning", "reasoning_effort", "service_tier", "prompt_cache_key", "include", "store", "client_metadata"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

const FNS = ["openaiResponsesToOpenAIRequest", "openaiToOpenAIResponsesRequest"];
let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const fn = pick(FNS);
  const model = pick(["m", "gpt-4", 5, null, undefined, ""]);
  const b = fn === "openaiResponsesToOpenAIRequest" ? pick([respBody(), rv(3), null, "str", 5, [], "abc"]) : pick([chatBody(), rv(3), null, "str", 5, [], "abc"]);
  const stream = pick([true, false, undefined, 0, "s", null]);
  const cred = pick([null, {}, { rawHeaders: {} }]);
  const args = [model, b, stream, cred, E];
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
    if (fail < 10) {
      fail++;
      console.log("FAIL", fn, JSON.stringify(args).slice(0, 300));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
