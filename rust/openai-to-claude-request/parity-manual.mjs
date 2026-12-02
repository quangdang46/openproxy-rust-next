// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// args: [model, body, stream, env] — env = {maxOutput} injected ceiling.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const E_HI = { maxOutput: 128000 };
const E_DEF = { maxOutput: undefined };
let pass = 0, fail = 0;
const cases = [];
const a = (...args) => cases.push(["openaiToClaudeRequest", ...args]);
const b = (...args) => cases.push(["openaiToClaudeRequestForAntigravity", ...args]);

// ---- body/model/env edge cases ----
for (const body of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: [null, 0, "s"] }])
  a("m", body, true, E_DEF);
for (const env of [null, undefined, 5, "x", [], {}, { maxOutput: 0 }, { maxOutput: null }, { maxOutput: "64000" }, { maxOutput: { x: 1 } }])
  a("m", { messages: [] }, true, env);
a("m", { messages: [{ role: "user", content: "hi" }] }, "yes", E_HI);
a(null, { messages: [] }, true, E_DEF);
a(42, { messages: [] }, true, E_DEF);
a("claude-opus-4-8", { messages: [], max_tokens: 200000 }, true, E_HI);
a("claude-opus-4-8", { messages: [], max_tokens: 200000 }, true, { maxOutput: 4096 });
a("m", { max_tokens: 100, tools: [{}], thinking: { budget_tokens: 50000 }, messages: [] }, true, E_HI);
a("m", { temperature: 0.7, messages: [] }, true, E_DEF);
a("m", { temperature: null, messages: [] }, true, E_DEF);

// ---- system + roles + merging ----
a("m", { messages: [
  { role: "system", content: "be nice" },
  { role: "system", content: [{ type: "text", text: "l1" }, { type: "text", text: "l2" }, { type: "image_url" }] },
  { role: "developer", content: "dev" },
  { role: "user", content: "u1" },
  { role: "user", content: "u2" },
  { role: "assistant", content: "a1" },
  { role: "assistant", content: "a2" },
] }, true, E_DEF);
a("m", { messages: [
  { role: "user", content: [
    { type: "text", text: "look" },
    { type: "tool_result", tool_use_id: "tu1", content: "tr" },
    { type: "text", text: "more" },
  ]},
  { role: "assistant", content: [{ type: "tool_use", id: "tu1", name: "f", input: {} }] },
] }, true, E_DEF);
a("m", { messages: [
  { role: "tool", tool_call_id: "t1", content: "result1", is_error: true },
  { role: "tool", tool_call_id: "t2", content: [
    { type: "text", text: "sunny" },
    { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } },
    { type: "image_url", image_url: { url: "https://x/img.png" } },
    { type: "image", source: { type: "url", url: "https://y" } },
    { type: "image_url", image_url: { url: "ftp://nope" } },
    { type: "image_url", image_url: {} },
  ], status: "error" },
  { role: "user", content: "after" },
] }, true, E_DEF);
a("m", { messages: [
  { role: "tool", tool_call_id: "t9", content: [
    { type: "image_url", image_url: { url: "data:application/pdf;base64,JVBERi0=" } },
    { type: "text", text: "" },
    { type: "unknown", x: 1 },
  ]},
] }, true, E_DEF);
a("m", { messages: [
  { role: "user", content: [
    { type: "file", file: { file_data: "data:application/pdf;base64,JVBERi0=" } },
    { type: "file", file: { file_data: "data:image/png;base64,QUJD" } },
    { type: "file", file: { file_data: "https://x/doc.pdf" } },
    { type: "file" },
  ]},
] }, true, E_DEF);
a("m", { messages: [
  { role: "assistant", content: [
    { type: "text", text: "answer" },
    { type: "thinking", thinking: "secret", signature: "sig", cache_control: { type: "ephemeral" } },
  ], tool_calls: [
    { type: "function", id: "call_1", function: { name: "get_weather", arguments: "{\"city\":\"SF\"}" } },
    { type: "function", id: "call_2", function: { name: "bad_args", arguments: "not json {" } },
    { type: "function", id: "call_3", function: { name: "num_args", arguments: 42 } },
    { type: "function", id: "call_4", function: { name: "obj_args", arguments: { a: 1 } } },
    { type: "other", function: { name: "skipped" } },
  ]},
] }, true, E_DEF);
a("m", { messages: [
  { role: "assistant", content: [{ type: "thinking", text: "only thinking" }] },
] }, true, E_DEF);
a("m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "x", name: "f", input: {} }] },
  { role: "tool", tool_call_id: "x", content: "r" },
  { role: "assistant", content: "tail" },
] }, true, E_DEF);

// ---- response_format ----
a("m", { response_format: { type: "json_object" }, messages: [] }, true, E_DEF);
a("m", { response_format: { type: "json_schema", json_schema: { schema: { type: "object", properties: { a: { type: "string" } }, required: ["a"] } } }, messages: [] }, true, E_DEF);
a("m", { response_format: { type: "json_schema", json_schema: { schema: [1, { b: null }, "x", true, 2.5] } }, messages: [] }, true, E_DEF);
a("m", { response_format: { type: "json_schema" }, messages: [] }, true, E_DEF);
a("m", { response_format: { type: "json_schema", json_schema: null }, messages: [] }, true, E_DEF);
a("m", { response_format: { type: "text" }, messages: [] }, true, E_DEF);
a("m", { response_format: "json_object", messages: [] }, true, E_DEF);
a("m", { response_format: null, messages: [] }, true, E_DEF);

// ---- tools + tool_choice ----
a("m", { messages: [], tools: [
  { type: "function", function: { name: "echo", description: "echoes", parameters: { type: "object" } } },
  { function: { name: "legacy", description: "no type" } },
  { type: "web_search_20250305", name: "search" },
  { type: "function" },
  { type: "function", function: {} },
  null, "junk", 42,
] }, true, E_DEF);
a("m", { messages: [], tools: [
  { type: "function", function: { name: "a", parameters: null, input_schema: { type: "object", properties: { x: 1 } } } },
  { type: "function", function: { name: "b", description: 0, parameters: "notobj" } },
] }, true, E_DEF);
a("m", { messages: [], tools: "not-array" }, true, E_DEF);
for (const tc of ["auto", "required", "none", "bogus", { type: "function", function: { name: "forced" } }, { type: "auto" }, { type: "any" }, { type: "tool", name: "t" }, { type: "function" }, { type: "bogus" }, { function: { name: "x" }, type: "auto" }, 0, {}, null])
  a("m", { messages: [], tool_choice: tc }, true, E_DEF);

// ---- antigravity export ----
b("m", { messages: [
  { role: "system", content: "user sys" },
  { role: "assistant", content: [{ type: "tool_use", id: "i", name: "n", input: {} }], tool_calls: [
    { type: "function", id: "c", function: { name: "toolA", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "c", content: "r" },
], tools: [
  { type: "function", function: { name: "toolA", parameters: { type: "object" } } },
  { type: "web_search_20250305", name: 123 },
] }, true, E_DEF);
b("m", null, true, E_DEF);
b("m", {}, true, E_DEF);
b("m", { messages: [{ role: "user", content: "hi" }] }, true, E_HI);
// duplicate tool names -> Map last-wins, size counts once
a("m", { messages: [], tools: [
  { type: "function", function: { name: "dup" } },
  { type: "function", function: { name: "dup" } },
] }, true, E_DEF);

for (const [fn, ...args] of cases) {
  let r, o, rErr, oErr;
  try { r = rust[fn](...args); } catch (e) { rErr = e; }
  try { o = oracle[fn](...args); } catch (e) { oErr = e; }
  try {
    assert.deepStrictEqual(rErr ? String(rErr.message || rErr) : r, oErr ? String(oErr.message || oErr) : o);
    pass++;
  } catch (e) {
    fail++;
    console.log("FAIL", fn, JSON.stringify(args).slice(0, 300));
    console.log("  rust :", JSON.stringify(rErr ? String(rErr.message || rErr) : r)?.slice(0, 300));
    console.log("  oracl:", JSON.stringify(oErr ? String(oErr.message || oErr) : o)?.slice(0, 300));
  }
}
console.log(`${pass}/${cases.length} parity`);
process.exit(fail ? 1 : 0);
