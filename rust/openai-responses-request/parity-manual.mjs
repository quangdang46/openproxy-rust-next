// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// args: [model, body, stream, credentials, entropy]
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const E = { now: 1767225600000 };
let pass = 0, fail = 0;
const cases = [];
const a = (...args) => cases.push(["openaiResponsesToOpenAIRequest", ...args, E]);
const b = (...args) => cases.push(["openaiToOpenAIResponsesRequest", ...args, E]);

// ---- direction A ----
for (const body of [null, undefined, 5, "s", [], {}, { input: null }, { input: "" }, { input: 0 }, { input: "str" }, { input: [] }, { input: {} }]) a("m", body, true, null);
a("m", { input: "x", instructions: "sys" }, true, null);
a("m", { input: [{ type: "message", role: "user", content: [
  { type: "input_text", text: "a" }, { type: "output_text", text: "b" },
  { type: "input_image", image_url: "u", detail: "high" },
  { type: "input_image", file_id: "f" }, { type: "input_image" },
  { type: "other" }, "raw", null,
] }] }, true, null);
a("m", { input: [
  { type: "function_call", call_id: "c1", name: "f", arguments: "{}" },
  { type: "custom_tool_call", call_id: "c2", name: "cust", input: { x: 1 } },
  { type: "function_call", call_id: "c3", name: "  ", arguments: "{}" },
  { type: "function_call_output", call_id: "c1", output: "done" },
  { type: "custom_tool_call_output", call_id: "c2", output: { r: 1 } },
  { type: "reasoning", summary: [{ text: "s" }], encrypted_content: "E" },
  { type: "message", role: "assistant", content: "answer" },
  { type: "additional_tools", tools: [{ type: "custom", name: "at" }] },
] }, true, null);
a("m", { input: [], tools: [
  { type: "function", function: { name: "fc", description: "d", parameters: {} } },
  { type: "function", name: "rf", description: "rd", parameters: { type: "object" }, strict: true },
  { type: "custom", name: "cu", format: { syntax: "py" } },
  { type: "function" }, { name: "noname" }, "str", null,
] }, true, null);
a("m", { input: "x", max_output_tokens: 9, reasoning: { effort: "high" }, include: [], store: false }, true, null);
a("m", { input: "x", max_output_tokens: 9, max_tokens: 3 }, true, null);

// ---- direction B ----
for (const body of [null, undefined, { input: "passthrough" }, { input: [], max_tokens: 5 }]) b("m", body, true, null);
b("m", { input: [{ type: "message" }], max_tokens: 1, max_completion_tokens: 2 }, true, null);
b("m", { messages: [
  { role: "system", content: "sys" },
  { role: "developer", content: [{ text: "d" }] },
  { role: "system", content: "second" },
  { role: "user", content: "hi" },
  { role: "assistant", reasoning_content: "think", content: [
    { type: "text", text: "a" },
    { type: "image_url", image_url: { url: "u", detail: "low" } },
    { type: "image_url", image_url: "str-url" },
    { type: "input_image", image_url: "keep", detail: "x" },
    { type: "weird", text: "wt" },
    { type: "weird2" },
    "raw",
  ]},
  { role: "assistant", tool_calls: [
    { id: "call_1", function: { name: " fn ", arguments: "{}" } },
    { id: "x".repeat(200), function: { name: "n".repeat(200), arguments: { a: 1 } } },
    { id: null, function: { name: "", arguments: "skip" } },
    { id: "c", function: { arguments: "noname" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: "out" },
  { role: "tool", tool_call_id: "t2", content: { o: 1 } },
  { role: "other", content: "ignored" },
], tools: [
  { type: "function", function: { name: "f1", description: "d", parameters: { type: "object" }, strict: true } },
  { type: "function", function: { name: "  ", description: "skip" } },
  { type: "custom", name: "passthrough" },
], temperature: 0.1, max_tokens: 64, reasoning_effort: "high", service_tier: "auto" }, true, null);
b("m", { messages: [], tools: [{ type: "function", function: { name: "x".repeat(300) } }] }, true, null);
b("m", { messages: [{ role: "assistant", encrypted_content: "ENC", content: "a" }, { role: "assistant", reasoning_details: [{ text: "d1" }, { content: "d2" }], content: "b" }] }, true, null);
b("m", {}, true, null);
b("m", { messages: null }, true, null);
b("m", { messages: 5 }, true, null);
b("m", { messages: "abc" }, true, null);
b(42, null, true, null);
b("m", null, true, null);

for (const [fn, ...args] of cases) {
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (err) { gerr = err; }
  try { want = oracle[fn](...args); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", fn, JSON.stringify(args).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
