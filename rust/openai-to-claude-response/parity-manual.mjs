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
const resp = (c, s, e = E) => cases.push([c, s, e]);
const MAP = (p) => new Map(p);
const ST = (o) => ({ toolCalls: new Map(), ...o });
const CH = (o) => ({ choices: [{ index: 0, delta: {}, finish_reason: null }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });

// falsy chunk / missing choices / entropy
for (const c of [null, 0, "", false, undefined]) resp(c, {});
resp(null, {}, null); resp(null, {}, {}); resp(5, {}, { now: "x" });
resp({}, {}, E); resp({ choices: [] }, {}, E); resp({ choices: [null] }, {}, E);
resp({ choices: [0] }, {}, E); resp({ choices: "s" }, {}, E); resp(5, {}, E); resp("s", {}, E); resp([], {}, E);

// state edge (arrays excluded — named-prop wire limit)
for (const s of [undefined, null, 5, "s", true]) {
  resp(D({ content: "hi" }), s);
  resp(D({}, { finish_reason: "stop" }), s);
}

// usage tracking
resp(CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), ST({}));
resp(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: { cached_tokens: 3, cache_creation_tokens: 2 } } }), ST({}));
resp(CH({ usage: { prompt_tokens: 2, completion_tokens: 1, prompt_tokens_details: { cached_tokens: 3, cache_creation_tokens: 4 } } }), ST({}));
resp(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: null } }), ST({}));
resp(CH({ usage: [] }), ST({})); resp(CH({ usage: "s" }), ST({}));
resp(CH({ usage: { prompt_tokens: 10 } }), ST({ usage: { input_tokens: 1, output_tokens: 2 } }));

// message_start variants
resp(D({}), ST({}));
resp(D({}), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 5 }));
resp(CH({ id: "chatcmpl-abc12345", model: "m" }), ST({}));
resp(CH({ id: "chatcmpl-x", model: "m" }), ST({}));
resp(CH({ id: "chat", model: "m" }), ST({}));
resp(CH({ id: "", model: "m" }), ST({}));
resp(CH({ id: 5, model: "m" }), ST({}));
resp(CH({ id: null, model: "m", extend_fields: { requestId: "req_12345678" } }), ST({}));
resp(CH({ id: "chatcmpl-x", model: "m", extend_fields: { requestId: 5 } }), ST({}));
resp(CH({ id: "chatcmpl-x", model: null }), ST({}));
resp(CH({ id: "chatcmpl-abcdefgh", model: "m", usage: { prompt_tokens: 3, completion_tokens: 1 } }), ST({}));

// reasoning extraction
const RS = () => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 });
resp(D({ reasoning_content: "think" }), RS());
resp(D({ reasoning: "r" }), RS());
resp(D({ reasoning_content: "", reasoning: "r2" }), RS());
resp(D({ reasoning_details: [{ text: "a" }, { content: "b" }, "c", {}, null, 5] }), RS());
resp(D({ reasoning_details: "s" }), RS());
resp(D({ reasoning_content: "t1", content: "c1" }), RS());

// content blocks
resp(D({ content: "hi" }), RS());
resp(D({ content: "" }), RS());
resp(D({ content: 5 }), RS());
resp(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: false }));
resp(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: true }));
resp(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: "s" }));

// tool_calls
const TCB = (o) => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, ...o });
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "proxy_Read", arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: 5, arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: null, arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "call_1" }] }), TCB({}));
resp(D({ tool_calls: [{ index: null, id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: "", id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "{\"a\":" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: 5 } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
resp(D({ tool_calls: [{ index: 7, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([[0, { id: "c", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
resp(D({ tool_calls: [{ index: 0, function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: MAP([]) }));
resp(D({ tool_calls: "s" }), TCB({})); resp(D({ tool_calls: 5 }), TCB({})); resp(D({ tool_calls: {} }), TCB({}));
resp(D({ tool_calls: [null] }), TCB({})); resp(D({ tool_calls: [5] }), TCB({})); resp(D({ tool_calls: [{}] }), TCB({}));
resp(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: {} }));
resp(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: 5 }));
resp(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: 5 }));
resp(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: null }));
resp(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: new Set() }));

// finish_reason
for (const r of ["stop", "length", "tool_calls", "content_filter", "weird", 5]) {
  resp(D({}, { finish_reason: r }), TCB({}));
}
resp(D({}, { finish_reason: "stop" }), TCB({ usage: { input_tokens: 3, output_tokens: 4 } }));
resp(D({}, { finish_reason: "stop" }), TCB({ usage: 5 }));
resp(D({}, { finish_reason: "stop" }), TCB({ usage: "s" }));
resp(D({}, { finish_reason: "stop" }), TCB({ usage: null }));
resp(D({}, { finish_reason: "tool_calls" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }], [2, { id: "c2", name: "proxy_Read", blockIndex: 4 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":\"5000\",\"offset\":\"-3\",\"pages\":\"1-3\",\"file_path\":\"a.txt\"}"], [2, "not-json{{{"]])
}));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":\"10\",\"offset\":\"5\",\"pages\":\"1-2\",\"file_path\":\"doc.PDF\"}"]])
}));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":0,\"offset\":-5}"]])
}));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "5"]])
}));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"pages\":\"x\"}"]])
}));
resp(D({}, { finish_reason: "stop" }), TCB({ toolCalls: {}, toolArgBuffers: MAP([]) }));
resp(D({}, { finish_reason: "stop" }), TCB({ toolCalls: 5 }));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: 5
}));
resp(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: MAP([[0, ""]])
}));
resp(D({ reasoning_content: "r", content: "c", tool_calls: [{ index: 0, id: "t", function: { name: "f", arguments: "" } }] }, { finish_reason: "stop" }), TCB({}));
resp(D({}, { finish_reason: "stop" }), TCB({ finishReason: "length" }));

// sequences via carried state
{
  const s1 = TCB({});
  resp(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "Read", arguments: "" } }] }), s1);
  resp(D({ tool_calls: [{ index: 0, function: { name: "Read", arguments: "{\"limit\":\"500\"}" } }] }), s1);
  resp(D({ tool_calls: [{ index: 0, function: { arguments: "}" } }] }), s1);
  resp(D({}, { finish_reason: "tool_calls" }), s1);
}
{
  const s2 = RS();
  resp(D({ reasoning_content: "think" }), s2);
  resp(D({ content: "answer" }), s2);
  resp(D({}, { finish_reason: "length" }), s2);
}

for (const [c, s, e] of cases) {
  let got, want, gerr, werr;
  try {
    got = rust.openaiToClaudeResponse(c, s, e);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) };
  } catch (err) { gerr = err; }
  try { want = oracle.openaiToClaudeResponse(c, s, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify([c, s]).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 350));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 350));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
