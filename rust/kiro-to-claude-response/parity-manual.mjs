// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

const E = { now: 1700000000000 };
let pass = 0, fail = 0;
const cases = [];
const resp = (fn, ...args) => cases.push([fn, ...args]);
const MAP = (p) => new Map(p);
const ST = (o) => ({ toolCalls: new Map(), ...o });
const CH = (o) => ({ choices: [{ index: 0, delta: {} }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });

// ── kiroToClaudeResponse: string chunks ──
for (const c of [null, "", "   ", "[DONE]", "  [DONE]  ", "data: [DONE]", "not json", "{bad", "\"str\"", "5", "null", "true", "[1,2]", "data:x"]) {
  resp("kiroToClaudeResponse", c, {}, E);
}
resp("kiroToClaudeResponse", "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}", {}, E);
resp("kiroToClaudeResponse", "  data:{\"choices\":[{\"delta\":{\"reasoning_content\":\"r\"}}]}  ", {}, E);
resp("kiroToClaudeResponse", "data:{\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"t\",\"function\":{\"name\":\"f\",\"arguments\":\"{}\"}}]}}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":1}}", {}, E);

// ── falsy / malformed ──
for (const c of [null, 0, "", false, undefined, 5, "s", [], {}, { choices: [] }, { choices: null }, { choices: [null] }, { choices: [5] }, { choices: "s" }, { choices: [0] }]) {
  resp("kiroToClaudeResponse", c, {}, E);
}
for (const s of [undefined, null, 5, "s", true]) {
  resp("kiroToClaudeResponse", D({ content: "hi" }), s, E);
}
resp("kiroToClaudeResponse", D({ content: "hi" }), {}, null); resp("kiroToClaudeResponse", D({ content: "hi" }), {}, {});

// ── usage ──
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: 3, cache_creation_input_tokens: 2 } }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: "x", prompt_tokens_details: { cached_tokens: 4, cache_creation_tokens: 6 } } }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: null } }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: [] }), {}, E); resp("kiroToClaudeResponse", CH({ usage: "s" }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: "10", completion_tokens: 5 } }), {}, E);
resp("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10 } }), { usage: { input_tokens: 1 } }, E);

// ── message_start ──
resp("kiroToClaudeResponse", D({}), ST({}));
resp("kiroToClaudeResponse", D({}), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 5 }));
for (const id of ["chatcmpl-abc", "chatcmpl-x", "chat", "", 5, null, "chatcmpl-a-b-c"]) {
  resp("kiroToClaudeResponse", CH({ id, model: "m" }), ST({}));
}
resp("kiroToClaudeResponse", CH({ id: "chatcmpl-abcdefgh", model: null }), ST({}));
resp("kiroToClaudeResponse", CH({ id: "chatcmpl-abcdefgh", model: 0 }), ST({}));

// ── reasoning / content ──
const RS = () => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 });
for (const d of [
  { reasoning_content: "think" }, { reasoning: "r" }, { reasoning_content: "", reasoning: "r2" },
  { reasoning_content: 0, reasoning: "r3" }, { reasoning_content: "t", content: "c" },
  { content: "hi" }, { content: "" }, { content: 5 },
]) resp("kiroToClaudeResponse", D(d), RS());
resp("kiroToClaudeResponse", D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: false }));
resp("kiroToClaudeResponse", D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: true }));
resp("kiroToClaudeResponse", D({ reasoning_content: "r" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 1, textBlockClosed: false }));
resp("kiroToClaudeResponse", D({ reasoning_content: "r" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: "s" }));

// ── tool_calls ──
const TCB = (o) => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, ...o });
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "sanitized", arguments: "" } }] }), TCB({ toolNameMap: MAP([["sanitized", "client-name"]]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "sanitized", arguments: "" } }] }), TCB({ _toolNameMap: MAP([["sanitized", "client-name"]]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: 5 }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: {} }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: MAP([["x", "y"]]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: 5, arguments: "" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1" }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: null, id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: "", id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { name: "n", arguments: "x" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "{\"a\":" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "more" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([[0, "prev"]]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: MAP([]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: 5 } }] }), TCB({ toolCalls: MAP([[0, { id: "c", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: {}, toolArgBuffers: MAP([]) }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: 5 }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: 5 }));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: null }));
for (const tc of ["s", 5, {}, true]) resp("kiroToClaudeResponse", D({ tool_calls: tc }), TCB({}));
for (const tc of [[null], [5], [{}], ["ab"]]) resp("kiroToClaudeResponse", D({ tool_calls: tc }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "" } }, { index: 0, id: "call_1", function: { name: "n", arguments: "" } }] }), TCB({}));
resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { arguments: "x" } }] }), TCB({ toolCalls: MAP([[0, { id: "c", name: "n", blockIndex: 1 }]]), toolArgBuffers: MAP([]) }));

// ── finish_reason ──
for (const r of ["stop", "length", "tool_calls", "content_filter", "weird", 5, null, ""]) {
  resp("kiroToClaudeResponse", D({}, { finish_reason: r }), TCB({}));
}
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: { input_tokens: 3, output_tokens: 4 } }));
for (const u of [5, "s", null]) resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: u }));
resp("kiroToClaudeResponse", D({}, { finish_reason: "tool_calls" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }], [2, { id: "c2", name: "m", blockIndex: 4 }]]),
  toolArgBuffers: MAP([[0, "{\"a\":1}"], [2, "raw-not-json"]])
}));
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: MAP([[0, ""]])
}));
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ toolCalls: {}, toolArgBuffers: MAP([]) }));
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ toolCalls: 5 }));
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: 5
}));
resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ finishReason: "length" }));
resp("kiroToClaudeResponse", D({ reasoning_content: "r", content: "c", tool_calls: [{ index: 0, id: "t", function: { name: "f", arguments: "" } }] }, { finish_reason: "stop" }), TCB({}));

// sequences via carried state
{
  const s1 = TCB({});
  resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "Read", arguments: "" } }] }), s1, E);
  resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { name: "Read", arguments: "{\"a\":" } }] }), s1, E);
  resp("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { arguments: "1}" } }] }), s1, E);
  resp("kiroToClaudeResponse", D({}, { finish_reason: "tool_calls" }), s1, E);
}
{
  const s2 = RS();
  resp("kiroToClaudeResponse", D({ reasoning_content: "think" }), s2, E);
  resp("kiroToClaudeResponse", D({ content: "answer" }), s2, E);
  resp("kiroToClaudeResponse", D({}, { finish_reason: "length" }), s2, E);
}
{
  const s3 = ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0,
    thinkingBlockStarted: true, thinkingBlockIndex: 0, textBlockStarted: true, textBlockIndex: 1, textBlockClosed: false });
  resp("kiroToClaudeResponse", D({ reasoning_content: "r2", content: "c2" }), s3, E);
  resp("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), s3, E);
}

// ── kiroToClaudeNonStreaming ──
for (const d of [null, 5, {}, { choices: [] }, { choices: [null] }, { choices: [5] }, { choices: "s" }, "s", { choices: [{ message: { content: "hi" } }] }, { choices: [{ message: { content: "" } }] }, { choices: [{ message: { content: 5 } }] }]) {
  resp("kiroToClaudeNonStreaming", d, E);
}
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: "{\"a\":1}" } }] } }] }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: "bad json" } }] } }] }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: 5 } }] } }] }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ function: { name: "f", arguments: "{}" } }] } }] }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: "s" } }] }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "san", arguments: "{}" } }] } }], toolNameMap: MAP([["san", "orig"]]) }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "san", arguments: "{}" } }] } }], _toolNameMap: MAP([["san", "orig2"]]) }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "x", arguments: "{}" } }] } }], toolNameMap: 5 }, E);
resp("kiroToClaudeNonStreaming", { choices: [{ message: { content: "c", tool_calls: [null, 5, {}] } }] }, E);
resp("kiroToClaudeNonStreaming", { model: "m", usage: { prompt_tokens: 10, completion_tokens: 5 }, choices: [{ finish_reason: "stop" }] }, E);
resp("kiroToClaudeNonStreaming", { model: null, usage: { prompt_tokens: "x", completion_tokens: 5, cache_read_input_tokens: 3, cache_creation_input_tokens: 2 }, choices: [{ finish_reason: "length" }] }, E);
resp("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1, completion_tokens: 2, prompt_tokens_details: { cached_tokens: 4, cache_creation_tokens: 5 } }, choices: [{}] }, E);
resp("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1, completion_tokens: 2, prompt_tokens_details: null }, choices: [{}] }, E);
resp("kiroToClaudeNonStreaming", { usage: null, choices: [{}] }, E);
for (const fr of ["weird", null]) resp("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{ finish_reason: fr }] }, E);
resp("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{}] }, null);
resp("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{}] }, {});

for (const [fn, ...args] of cases) {
  let got, want, gerr, werr;
  try {
    got = rust[fn](...args);
    if (fn === "kiroToClaudeResponse" && got && typeof got === "object") {
      got = { response: revive(got.response), state: revive(got.state) };
    } else if (got && typeof got === "object" && fn === "kiroToClaudeNonStreaming") {
      got = revive(got);
    }
  } catch (err) { gerr = err; }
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
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 350));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 350));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
