// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let pass = 0, fail = 0;
const cases = [];
const resp = (...args) => cases.push(args);
const body = (o) => ({ messages: [], ...o });
const blk = (o) => ({ type: "text", text: "t", ...o });
const msg = (o) => ({ role: "user", content: "hi", ...o });

// body / opts edge shapes
for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }]) resp("m", b, true, {}, {});
resp("m", {}, true, {}, {});
resp("m", body({}), true, "cred", {});
for (const o of [undefined, null, 5, "s", {}, { preserveCacheControl: true }, { preserveCacheControl: 1 }, { preserveCacheControl: "" }]) {
  resp("m", body({ system: "sys", messages: [msg({ content: [blk()] })] }), true, {}, o);
  resp("m", body({ messages: [msg({ content: [blk()] })] }), true, {}, o);
  resp("m", body({}), true, {}, o);
}
resp("m", body({}), true, {}, undefined); // arity-4 call -> opts default

// max_tokens / adjustMaxTokens
resp("m", body({ max_tokens: 0 }), true, {}, {});
resp("m", body({ max_tokens: 100 }), true, {}, {});
resp("m", body({ max_tokens: 70000 }), true, {}, {});
resp("m", body({ max_tokens: "50" }), true, {}, {});
resp("m", body({ max_tokens: true }), true, {}, {});
resp("m", body({ max_tokens: 100, tools: [{ name: "t" }] }), true, {}, {});
resp("m", body({ max_tokens: 100, tools: [] }), true, {}, {});
resp("m", body({ max_tokens: 100, tools: "x" }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: { budget_tokens: 2000 } }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: { budget_tokens: 50000 } }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: { budget_tokens: 0 } }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: null }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: "x" }), true, {}, {});
resp("m", body({ max_tokens: 40000, thinking: { budget_tokens: "3000" } }), true, {}, {});
resp("m", body({ max_tokens: 10n, tools: [{ name: "t" }] }), true, {}, {});
resp("m", body({ max_tokens: 70000n }), true, {}, {});

// temperature !== undefined
resp("m", body({ temperature: undefined }), true, {}, {});
resp("m", body({ temperature: null }), true, {}, {});
resp("m", body({ temperature: 0 }), true, {}, {});
resp("m", body({ temperature: "hot" }), true, {}, {});

// system variants
resp("m", body({ system: "plain" }), true, {}, {});
resp("m", body({ system: "" }), true, {}, {});
resp("m", body({ system: 0 }), true, {}, {});
resp("m", body({ system: 5 }), true, {}, {});
resp("m", body({ system: "  \n\t  " }), true, {}, {});
resp("m", body({ system: "x-anthropic-billing-header: secret\nreal" }), true, {}, {});
resp("m", body({ system: "X-Anthropic-Billing-Header: s\r\nreal" }), true, {}, {});
resp("m", body({ system: "x-anthropic-billing-header:only" }), true, {}, {});
resp("m", body({ system: "prefix x-anthropic-billing-header: s\nreal" }), true, {}, {});
resp("m", body({ system: [{ text: "a" }, { text: "b" }, { text: "" }, { nope: 1 }, null] }), true, {}, {});
resp("m", body({ system: [{ text: "a" }] }), true, {}, { preserveCacheControl: true });
resp("m", body({ system: [{ text: "a", cache_control: { type: "ephemeral" } }, { text: "b" }] }), true, {}, { preserveCacheControl: true });
resp("m", body({ system: [{ text: "a", cache_control: { type: "ephemeral" } }, { text: "" , cache_control: { type: "ephemeral" } }, { text: "c" }] }), true, {}, { preserveCacheControl: true });
resp("m", body({ system: [{ text: "a", cache_control: { type: "ephemeral" } }] }), true, {}, {});
resp("m", body({ system: [{ text: "a", cache_control: { type: "ephemeral" } }] }), true, {}, { preserveCacheControl: false });
resp("m", body({ system: [{ text: "", cache_control: { type: "ephemeral" } }, { text: "b" }] }), true, {}, { preserveCacheControl: true });
resp("m", body({ system: [null, { text: "x" }] }), true, {}, {});
resp("m", body({ system: [{ text: "a", cache_control: 1 }, { cache_control: 1 }] }), true, {}, { preserveCacheControl: true });
resp("m", body({ system: [{ text: "a" }, { cache_control: 1 }] }), true, {}, { preserveCacheControl: true });

// message roles / content shapes
resp("m", body({ messages: [msg({ role: "system", content: "reminder" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "system", content: [{ type: "text", text: "r1" }, { type: "text", text: "r2" }, { type: "image" }, { type: "text", text: "  " }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "system", content: "  " })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "system", content: [{ type: "text", text: "x" }] })] }), true, {}, { preserveCacheControl: true });
resp("m", body({ messages: [msg({ role: "user", content: "str" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "assistant", content: "str" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "tool", content: "str" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "developer", content: "d" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: 5, content: "n" })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a", cache_control: { t: 1 } }] })] }), true, {}, { preserveCacheControl: true });
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a", cache_control: { t: 1 } }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }, { type: "image", source: { type: "base64", media_type: "image/png", data: "QQ==" } }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "image", source: { type: "url", media_type: "image/png", data: "QQ==" } }, { type: "image" }, { type: "image", source: null }, { type: "image", source: { type: "base64" } }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "fn", input: { a: 1 } }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "fn", input: null }, { type: "tool_use", id: "t2", name: "g" }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "fn", input: "str" }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "fn", input: 1e999 }] })] }), true, {}, {});
// tool_result blocks
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: "done" }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "text", text: "a" }, { type: "text", text: "b" }] }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "image", source: { type: "base64", media_type: "image/png", data: "QQ==" } }] }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "text", text: "" }, { type: "image", source: { type: "base64", media_type: "m", data: "d" } }] }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "text" }, { type: "other" }, null, 5] }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "image", source: { type: "url" } }, { type: "text", text: "  " }] }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: 42 }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: { a: 1 } }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: null }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "text", text: "a" }] }, { type: "text", text: "after" }] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "image", source: { type: "base64", media_type: "m", data: "d" } }] }, { type: "text", text: "after" }] })] }), true, {}, {});
// ordering: tool_results + parts -> [tool msgs..., user msg]
resp("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "fn", input: {} }, { type: "text", text: "note" }] }),
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: "r" }, { type: "text", text: "u" }] }),
] }), true, {}, {});
// unknown / mixed blocks
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "weird" }, { type: "text", text: "a" }, 5, null] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [null] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{}] })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: 5 })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: null })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: { type: "text", text: "bare" } })] }), true, {}, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }] }), null, 5, "s"] }), true, {}, {});

// fixMissingToolResponsesOpenAI
resp("m", body({ messages: [
  { role: "assistant", content: "", tool_calls: [{ id: "c1", type: "function", function: { name: "f", arguments: "{}" } }, { id: "c2", type: "function", function: { name: "g", arguments: "{}" } }] },
  { role: "user", content: "interrupt" },
] }), true, {}, {});
resp("m", body({ messages: [
  { role: "assistant", content: "", tool_calls: [{ id: "c1" }] },
  { role: "tool", tool_call_id: "c1", content: "r" },
  { role: "tool", tool_call_id: "cX", content: "rx" },
] }), true, {}, {});
resp("m", body({ messages: [
  { role: "assistant", content: "", tool_calls: [{ id: "c1" }, { id: "c1" }] },
] }), true, {}, {});
resp("m", body({ messages: [
  { role: "assistant", content: "", tool_calls: [{ id: 5 }] },
  { role: "tool", tool_call_id: 5, content: "r" },
] }), true, {}, {});
resp("m", body({ messages: [
  { role: "assistant", content: "", tool_calls: "yes" },
  { role: "assistant", content: "", tool_calls: [] },
  { role: "assistant", content: "", tool_calls: [null] },
] }), true, {}, {});
resp("m", body({ messages: [
  { role: "assistant", tool_calls: [{ id: "c1" }] },
  { role: "tool", content: "no id" },
  { role: "tool", tool_call_id: "", content: "empty id" },
  { role: "tool", tool_call_id: "c1", content: "late" },
] }), true, {}, {});

// tools / tool_choice
resp("m", body({ tools: [{ name: "f", description: "d", input_schema: { type: "object" } }] }), true, {}, {});
resp("m", body({ tools: [{ name: "f" }, { name: "g", description: 5, input_schema: null }, null] }), true, {}, {});
resp("m", body({ tools: [] }), true, {}, {});
resp("m", body({ tools: "x" }), true, {}, {});
resp("m", body({ tool_choice: "auto" }), true, {}, {});
resp("m", body({ tool_choice: "none" }), true, {}, {});
resp("m", body({ tool_choice: "" }), true, {}, {});
resp("m", body({ tool_choice: { type: "auto" } }), true, {}, {});
resp("m", body({ tool_choice: { type: "any" } }), true, {}, {});
resp("m", body({ tool_choice: { type: "tool", name: "f" } }), true, {}, {});
resp("m", body({ tool_choice: { type: "tool" } }), true, {}, {});
resp("m", body({ tool_choice: { type: "other" } }), true, {}, {});
resp("m", body({ tool_choice: 5 }), true, {}, {});
resp("m", body({ tool_choice: { type: "tool", name: 5 } }), true, {}, {});

// reasoning fields
resp("m", body({ reasoning_effort: "high" }), true, {}, {});
resp("m", body({ reasoning_effort: undefined, output_config: { effort: "low" } }), true, {}, {});
resp("m", body({ output_config: { effort: "low" } }), true, {}, {});
resp("m", body({ reasoning: { effort: "max" } }), true, {}, {});
resp("m", body({ reasoning_effort: null, reasoning: { effort: "x" } }), true, {}, {});
resp("m", body({ reasoning: { effort: "x", other: 1 } }), true, {}, {});
resp("m", body({ reasoning: "str" }), true, {}, {});
resp("m", body({ reasoning: null }), true, {}, {});
resp("m", body({ reasoning_effort: "h", reasoning: { effort: "x" } }), true, {}, {});

// combined kitchen sink
resp("claude-3", body({
  max_tokens: 100, temperature: 0.7, system: [{ text: "sys" }],
  messages: [
    { role: "system", content: "rem" },
    { role: "user", content: [{ type: "text", text: "q" }, { type: "image", source: { type: "base64", media_type: "image/png", data: "QQ==" } }] },
    { role: "assistant", content: [{ type: "tool_use", id: "t1", name: "f", input: { x: 1 } }, { type: "text", text: "calling" }] },
    { role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: [{ type: "text", text: "res" }] }] },
  ],
  tools: [{ name: "f", description: "d", input_schema: { type: "object", properties: {} } }],
  tool_choice: { type: "tool", name: "f" },
  reasoning_effort: "high", reasoning: { effort: "high" },
}), false, { apiKey: "k" }, { preserveCacheControl: true });

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.claudeToOpenAIRequest(...args); } catch (err) { gerr = err; }
  try { want = oracle.claudeToOpenAIRequest(...args); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify(args).slice(0, 300));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 400));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 400));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
