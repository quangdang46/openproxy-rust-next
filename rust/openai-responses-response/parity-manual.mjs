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
const SET = (a) => new Set(a);
const A = "openaiToOpenAIResponsesResponse";
const B = "openaiResponsesToOpenAIResponse";
const CH = (o) => ({ choices: [{ index: 0, delta: {}, finish_reason: null }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });
const AS = (o) => ({
  started: true, responseId: "resp_x", created: 1700000000, seq: 0,
  reasoningId: null, reasoningIndex: null, reasoningBuf: "", reasoningDone: false,
  reasoningPartAdded: false, inThinking: false,
  msgItemAdded: {}, msgContentAdded: {}, msgTextBuf: {}, msgItemDone: {},
  funcNames: {}, funcCallIds: {}, funcItemAdded: {}, funcArgsBuf: {},
  funcItemDone: {}, funcArgsDone: {}, completedOutputItems: new Map(),
  completedSent: false, responsesUsage: null, completionPending: false,
  targetFormat: "openai", customToolNames: new Set(),
  ...o,
});
const BS = (o) => ({
  started: true, chatId: "chatcmpl-abc", created: 1700000000,
  toolCallIndex: 0, currentToolCallId: null,
  respToolChatIndex: new Map(), respToolArgsEmitted: new Set(),
  finishReasonSent: false, finishReason: null, usage: null, model: "m",
  ...o,
});

// ── A: falsy / flush ──
for (const c of [null, 0, "", false, undefined, 5, "s", [], true, {}]) resp(A, c, {});
for (const s of [{}, AS({}), AS({ completedSent: true }), AS({ msgItemAdded: { "0": true }, msgTextBuf: { "0": "t" } }), AS({ reasoningId: "rs", reasoningIndex: 0, reasoningBuf: "b" }), AS({ funcCallIds: { "0": "c1" }, funcNames: { "0": "f" } }), AS({ completedOutputItems: MAP([[2, {a:1}], [0, {b:2}]]) })]) {
  resp(A, null, s);
}
for (const s of [null, 5, "s", [], {}]) resp(A, D({ content: "hi" }), s);

// ── A: usage ──
resp(A, CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), AS({}));
resp(A, CH({ usage: { input_tokens: 7, output_tokens: 3, input_tokens_details: { cached_tokens: 2 }, output_tokens_details: { reasoning_tokens: 1 } } }), AS({}));
resp(A, CH({ usage: { prompt_tokens: 0, completion_tokens: 0 } }), AS({}));
resp(A, CH({ usage: { prompt_tokens: "10", completion_tokens: 5 } }), AS({}));
resp(A, CH({ choices: [], usage: { prompt_tokens: 3, completion_tokens: 2 } }), AS({ completionPending: true }));
resp(A, CH({ choices: [], usage: { prompt_tokens: 3, completion_tokens: 2 } }), AS({ completionPending: true, targetFormat: "claude" }));
resp(A, { usage: { prompt_tokens: 1, completion_tokens: 1 } }, AS({}));

// ── A: choices/delta edges ──
for (const c of [CH({ choices: [null] }), CH({ choices: [5] }), CH({ choices: [{ index: "x", delta: { content: "c" } }] }), CH({ choices: [{ index: 2.7, delta: { content: "c" } }] }), CH({ choices: [{ delta: { content: "c" } }] }), CH({ choices: [{ index: 0 }] }), CH({ choices: [{ index: 0, delta: null }] }), CH({ choices: [{ index: 0, delta: 5 }] }), CH({ choices: [{ index: 0, delta: "s" }] })]) {
  resp(A, c, AS({}));
}
resp(A, { id: "chatcmpl-1", choices: [{ index: 0, delta: { content: "x" } }] }, AS({ started: false, responseId: null }));
resp(A, { id: 5, choices: [{ index: 0, delta: { content: "x" } }] }, AS({}));

// ── A: reasoning ──
for (const d of [
  { reasoning_content: "think" }, { reasoning: "r" }, { reasoning_content: "", reasoning: "r2" },
  { reasoning_details: [{ text: "a" }, { content: "b" }, "c", {}, null, 5] }, { reasoning_details: "s" },
  { reasoning_content: 5, reasoning: 6 }, { reasoning_content: "t1", content: "c1" },
]) resp(A, D(d), AS({}));
resp(A, D({ reasoning_content: "more" }), AS({ reasoningId: "rs_r_0", reasoningIndex: 0, reasoningBuf: "a" }));
resp(A, D({ reasoning_content: "x" }), AS({ started: false }));

// ── A: content / think ──
for (const d of [
  { content: "hi" }, { content: "" }, { content: 5 }, { content: "<think>secret</think>answer" },
  { content: "pre<think>mid" }, { content: "</think>after" }, { content: "a</think>b</think>c" },
  { content: "<think>only" }, { content: "inside" },
]) resp(A, D(d), d.content === "inside" ? AS({ inThinking: true, reasoningId: "rs", reasoningIndex: 0, reasoningBuf: "" }) : AS({}));
resp(A, D({ content: "x" }), AS({ msgItemAdded: { "0": true }, msgContentAdded: { "0": true }, msgTextBuf: { "0": "prev" } }));
resp(A, D({ content: "x" }), AS({ msgItemAdded: { "0": true }, msgItemDone: { "0": true } }));
resp(A, CH({ choices: [{ index: 1, delta: { content: "second" } }] }), AS({}));
resp(A, CH({ choices: [{ index: "k", delta: { content: "stridx" } }] }), AS({}));

// ── A: tool_calls ──
resp(A, D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "f", arguments: "{\"a\":" } }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, function: { name: "f", arguments: "{}" } }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1" }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f" } }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: 5, arguments: "x" } }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: null }] }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "{\"input\":\"ls\"}" } }] }), AS({ customToolNames: SET(["exec"]) }));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "raw" } }] }), AS({ customToolNames: SET(["exec"]) }));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "{\"input\":5}" } }] }), AS({ customToolNames: SET(["exec"]) }));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "a" } }, { index: 1, id: "c2", function: { name: "g", arguments: "b" } }] }), AS({}));
for (const tc of [[], "s", 5, {}, null, [null, 5, "s", {}]]) resp(A, D({ tool_calls: tc }), AS({}));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcNames: { "0": "prev" }, funcCallIds: { "0": "old" }, funcItemAdded: { "0": true }, funcArgsBuf: { "0": "buf" } }));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcNames: { "0": "f" }, funcItemAdded: { "0": true }, customToolNames: SET(["f"]) }));
resp(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ customToolNames: 5 }));
resp(A, D({ tool_calls: [{}] }), AS({}));

// ── A: finish / completion ──
resp(A, CH({ choices: [{ index: 0, delta: { content: "done" }, finish_reason: "stop" }] }), AS({}));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ responsesUsage: { input_tokens: 1, output_tokens: 1, total_tokens: 2 } }));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ targetFormat: "claude" }));
resp(A, CH({ choices: [{ index: 0, delta: { reasoning_content: "r" }, finish_reason: "stop" }] }), AS({}));
resp(A, CH({ choices: [{ index: 0, delta: { tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "{\"k\":1}" } }] }, finish_reason: "stop" }] }), AS({}));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: { "0": true, "2": true }, msgItemDone: {}, msgTextBuf: { "0": "t0", "2": "t2" }, funcCallIds: { "1": "c1" }, funcNames: { "1": "f" }, funcArgsBuf: { "1": "{}" }, funcItemDone: {} }));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ completedOutputItems: MAP([[0, {x:1}], ["s", {y:2}], [1.5, {z:3}]]) }));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: "s" }));
resp(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: 5 }] }), AS({}));

// ── B: flush ──
for (const c of [null, 0, "", false]) { resp(B, c, {}, E); resp(B, c, {}, null); }
resp(B, null, BS({ finishReasonSent: true }), E);
resp(B, null, BS({ started: false }), E);
resp(B, null, BS({ started: true, toolCallIndex: 2, currentToolCallId: "x" }), E);
resp(B, null, BS({ started: true, chatId: "", created: 0, model: "" }), E);
resp(B, null, BS({ started: true, usage: { prompt_tokens: 1 } }), E);
resp(B, null, BS({ started: true, usage: MAP([["a", 1]]) }), E);
resp(B, null, BS({ started: true, toolCallIndex: "x" }), E);
resp(B, null, "s", E); resp(B, null, 5, E);
resp(B, null, BS({ started: true }), { now: "notnum" });
resp(B, null, BS({ started: true }), { now: 1e21 });

// ── B: event extraction / text delta ──
for (const c of [5, "s", [], {}, { type: null }, { event: "response.output_text.delta", delta: "via-event" }, { data: { delta: "via-data" }, type: "response.output_text.delta" }, { type: "response.output_text.delta" }]) {
  resp(B, c, BS({}), E);
}
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({}), E);
resp(B, { type: "response.output_text.delta", delta: "" }, BS({}), E);
resp(B, { type: "response.output_text.delta", delta: "x", data: { delta: "nested" } }, BS({}), E);
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), E);
resp(B, { type: "response.output_text.delta", delta: "hi" }, "s", E);
resp(B, { type: "response.output_text.done", delta: "ignored" }, BS({}), E);

// ── B: output_item.added ──
const ADD = (item, extra = {}) => ({ type: "response.output_item.added", item, ...extra });
resp(B, ADD({ type: "function_call", call_id: "call_1", name: "get_weather", id: "fc_1" }), BS({}), E);
resp(B, ADD({ type: "custom_tool_call", call_id: "call_2", name: "exec" }), BS({}), E);
resp(B, ADD({ type: "function_call", name: "f" }), BS({}), E);
resp(B, ADD({ type: "function_call", call_id: "c", name: "f" }, { item_id: "it_1" }), BS({}), E);
resp(B, ADD({ type: "function_call", id: "i1", call_id: "c", name: "f" }, { item_id: "it_2" }), BS({ respToolChatIndex: MAP([["i1", 3]]) }), E);
resp(B, ADD({ type: "message", call_id: "c", name: "f" }), BS({}), E);
resp(B, ADD(null), BS({}), E); resp(B, ADD(5), BS({}), E); resp(B, ADD({}), BS({}), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: 5 }), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: null }), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: "f", id: undefined }), BS({ respToolChatIndex: MAP([["c1", 2]]) }), E);
resp(B, ADD({ type: "function_call", call_id: "", name: "f" }), BS({}), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: 5 }), BS({}), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ toolCallIndex: "x" }), E);
resp(B, ADD({ type: "function_call", id: "i1", call_id: "c2", name: "g" }), BS({ respToolChatIndex: MAP([["i1", 5]]) }), E);
resp(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ started: false }), E);

// ── B: arguments delta ──
const ARG = (delta, extra = {}) => ({ type: "response.function_call_arguments.delta", delta, ...extra });
resp(B, ARG("{\"a\":"), BS({}), E);
resp(B, ARG(""), BS({}), E); resp(B, ARG(0), BS({}), E); resp(B, ARG(null), BS({}), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 2]]) }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", "s"]]) }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i9", 1]]) }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: 3, currentToolCallId: "c" }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: 0, currentToolCallId: null }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: "x" }), E);
resp(B, ARG("x"), BS({ respToolChatIndex: MAP([]), toolCallIndex: 1 }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: null }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: 5 }), E);
resp(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: 5 }), E);
resp(B, { type: "response.custom_tool_call_input.delta", delta: "raw", item_id: "i1" }, BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
resp(B, { type: "response.function_call_arguments.delta", data: { delta: "d", item_id: "i2" } }, BS({ respToolChatIndex: MAP([["i2", 3]]) }), E);

// ── B: output_item.done ──
const DONE = (item, extra = {}) => ({ type: "response.output_item.done", item, ...extra });
resp(B, DONE({ type: "function_call", id: "i1", arguments: "{\"a\":1}" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
resp(B, DONE({ type: "custom_tool_call", id: "i1", arguments: "{\"input\":\"ls\"}" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: "x" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: SET([1]) }), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: "x" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: SET([9]) }), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: 5 }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
resp(B, DONE({ type: "function_call" }, { item_id: "i2" }), BS({ respToolChatIndex: MAP([["i2", 2]]) }), E);
resp(B, DONE({ type: "message", id: "i1" }), BS({}), E);
resp(B, DONE(null), BS({}), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: 5 }), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: null }), E);
resp(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", null]]) }), E);
resp(B, { type: "response.output_item.done", data: { item: { type: "function_call", id: "i9", arguments: "z" } } }, BS({ respToolChatIndex: MAP([["i9", 6]]) }), E);

// ── B: completed / done ──
const CMP = (resp_, extra = {}) => ({ type: "response.completed", data: { response: resp_ }, ...extra });
resp(B, CMP({ usage: { input_tokens: 10, output_tokens: 5 } }), BS({}), E);
resp(B, CMP({ usage: { prompt_tokens: 8, completion_tokens: 4, input_tokens_details: { cached_tokens: 3 }, cache_read_input_tokens: 2 } }), BS({}), E);
resp(B, CMP({ usage: { input_tokens: "10", output_tokens: 5 } }), BS({}), E);
resp(B, CMP({ usage: { input_tokens: 0, output_tokens: 5 } }), BS({}), E);
resp(B, CMP({ usage: null }), BS({}), E); resp(B, CMP({}), BS({}), E); resp(B, CMP(null), BS({}), E);
resp(B, CMP({ usage: { input_tokens: 1, output_tokens: 2 } }), BS({ finishReasonSent: true }), E);
resp(B, { type: "response.done", data: { response: { usage: { input_tokens: 3, output_tokens: 1 } } } }, BS({}), E);
resp(B, { type: "response.completed", response: { usage: { input_tokens: 3, output_tokens: 1 } } }, BS({}), E);
resp(B, { type: "response.completed", data: { response: { usage: { input_tokens: "x", output_tokens: "y" } } } }, BS({}), E);

// ── B: error / failed ──
const ERR = (error, extra = {}) => ({ type: "error", error, ...extra });
for (const e of [{ message: "boom" }, { message: "" }, {}, "string error", 5, null, { message: 5 }, { code: "E1" }]) {
  resp(B, ERR(e), BS({}), E);
}
resp(B, { type: "response.failed", data: { response: { error: { message: "resp err" } } } }, BS({}), E);
resp(B, { type: "error", data: { error: { message: "nested" } } }, BS({}), E);
resp(B, ERR({ message: "x" }), BS({ finishReasonSent: true }), E);
resp(B, { type: "error" }, BS({}), E);
resp(B, { type: "response.failed", data: {} }, BS({}), E);

// ── B: reasoning summary delta / ignored ──
resp(B, { type: "response.reasoning_summary_text.delta", delta: "think" }, BS({}), E);
resp(B, { type: "response.reasoning_summary_text.delta", delta: "" }, BS({}), E);
resp(B, { type: "response.reasoning_summary_text.delta" }, BS({}), E);
for (const t of ["response.created", "response.in_progress", "response.reasoning_summary_text.done", "weird", "", null]) {
  resp(B, { type: t, delta: "x" }, BS({}), E);
}
for (const s of [null, 5, "s", {}]) resp(B, { type: "response.output_text.delta", delta: "hi" }, s, E); // [] excluded: named-prop-on-array wire limitation
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false, respToolChatIndex: 5, respToolArgsEmitted: 5 }), E);
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), null);
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), {});
resp(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), { now: "s" });

for (const [fn, ...args] of cases) {
  let got, want, gerr, werr;
  try {
    got = rust[fn](...args);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) };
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
    console.log("FAIL", fn, JSON.stringify(args, (k, v) => v instanceof Map ? { $map: [...v] } : v instanceof Set ? { $set: [...v] } : v).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 350));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 350));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
