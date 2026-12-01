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
const ev = (type, extra = {}) => ({ type, ...extra });
const J = (o) => JSON.stringify(o);
const MID = () => ({ responseId: "chatcmpl-x", created: 1, model: "m", chunkIndex: 3, toolIndex: 2, toolIndexById: new Map([["tc1", 0]]), openTools: new Set(["tc1"]), openText: true, finishReason: null, usage: null });

for (const c of [null, 0, "", false, 5, "s", true, undefined]) resp(c, {});
resp(null, {}, null); resp(null, {}, {}); resp(null, {}, { now: "x" });
resp({ object: "chat.completion.chunk", choices: [] }, {});
resp({ object: "chat.completion.chunk" }, MID());
resp({ object: "other" }, {});
for (const s of ["", "   ", "\n\t ", "[DONE]", "data: [DONE]", "data:[DONE]", "data:   ", "not json", "{bad", "datax:{}", "data:"]) resp(s, {});
for (const s of [J(null), J(5), J("str"), J(true), J([]), J({}), J(ev("text-delta", { text: "hi" })), "data: " + J(ev("text-delta", { text: "hi" })), "  data: " + J(ev("reasoning-delta", { text: "r" })) + "  "]) resp(s, {});
resp("data: " + J(ev("text-delta", { text: "x" })), MID());
for (const c of [{}, { type: "" }, { type: null }, { type: 0 }, { type: 5 }, { type: "unknown" }, { type: "start" }, { type: "start-step" }, { type: "reasoning-start" }, { type: "reasoning-end" }, { type: "text-start" }, { type: "text-end" }, { type: "provider-metadata" }, { type: "message-metadata" }, [], [1, 2], "str", 5, null]) resp(c, {});
// state edge: undefined/null/primitive → throws on first typed event; ignored-type also ensures state!
for (const s of [undefined, null, 5, "s", true]) {
  resp(ev("text-delta", { text: "hi" }), s);
  resp(ev("start"), s);
  resp(ev("finish"), s);
}
// Array states excluded: named-prop mutations can't cross the JSON wire
// (adapter delegates them; recorded diff covers JSON-visible behavior).

// text-delta
resp(ev("text-delta", { text: "hello" }), {});
resp(ev("text-delta", { text: "hello" }), MID());
resp(ev("text-delta", { delta: "d" }), {});
resp(ev("text-delta", { text: "", delta: "d2" }), {});
resp(ev("text-delta", { text: 0, delta: "d3" }), {});
resp(ev("text-delta", { text: 5 }), {});
resp(ev("text-delta", { text: { a: 1 } }), {});
resp(ev("text-delta"), {});
resp(ev("text-delta", { text: "a" }), { responseId: "r", created: 9, model: "mm", chunkIndex: 0 });
resp(ev("text-delta", { text: "a" }), { responseId: "r", created: 9, model: "mm", chunkIndex: "0" });
resp(ev("text-delta", { text: "a", model: "evt" }), { responseId: "r", created: 1, model: "" });
resp(ev("text-delta", { text: "a" }), { responseId: "r", created: 1 });
resp(ev("text-delta", { text: "a" }), { responseId: 0 });
resp(ev("text-delta", { text: "x" }), { responseId: "r", chunkIndex: {}, toolIndex: {} });
resp(ev("text-delta", { text: "x" }), { responseId: "r", model: 5 });

// reasoning-delta
resp(ev("reasoning-delta", { text: "think" }), {});
resp(ev("reasoning-delta", { text: "think" }), MID());
resp(ev("reasoning-delta"), {});
resp(ev("reasoning-delta", { text: "" }), {});
resp(ev("reasoning-delta", { text: 7 }), {});

// tool-input-start
resp(ev("tool-input-start", { id: "t1", toolName: "fn" }), {});
resp(ev("tool-input-start", { toolCallId: "t2", toolName: "fn2" }), {});
resp(ev("tool-input-start", { toolName: "fn3" }), {});
resp(ev("tool-input-start", { id: "t1" }), MID());
resp(ev("tool-input-start", { id: "t1" }), { responseId: "r", created: 1, model: "m", toolIndexById: new Map([["t1", 5]]), openTools: new Set(), chunkIndex: 0 });
resp(ev("tool-input-start", { id: 42, toolName: "num" }), {});
resp(ev("tool-input-start", { id: "t", toolName: "" }), {});
resp(ev("tool-input-start"), {});
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: {} });
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: 5 });
resp(ev("tool-input-start", { id: "x" }), { responseId: "r" });
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: new Map(), openTools: {} });
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: new Map(), openTools: new Set(), toolIndex: "7", chunkIndex: 0 });
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: new Map(), openTools: new Set(), chunkIndex: 0 });
// toolIndex undefined → fallback id call_<now>, index undefined
resp(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: new Map(), openTools: new Set(), chunkIndex: 0 });
// missing id entirely → fallbackToolCallId(toolIndex)
resp(ev("tool-input-start", { toolName: "f" }), { responseId: "r", toolIndexById: new Map(), openTools: new Set(), toolIndex: 4, chunkIndex: 0 });
resp(ev("tool-input-start", { toolName: "f" }), { responseId: "r", toolIndexById: new Map(), openTools: new Set(), chunkIndex: 0 });

// tool-input-delta
resp(ev("tool-input-delta", { id: "tc1", delta: "args" }), MID());
resp(ev("tool-input-delta", { toolCallId: "tc1", inputTextDelta: "itd" }), MID());
resp(ev("tool-input-delta", { id: "nope", delta: "x" }), MID());
resp(ev("tool-input-delta", { delta: "x" }), MID());
resp(ev("tool-input-delta", { id: "tc1" }), MID());
resp(ev("tool-input-delta", { id: "tc1", delta: 5 }), MID());
resp(ev("tool-input-delta", { id: "tc1", delta: "" }), MID());
resp(ev("tool-input-delta", { id: "x" }), { responseId: "r", toolIndexById: {} });
resp(ev("tool-input-delta", { id: "x" }), { responseId: "r" });
resp(ev("tool-input-delta", { id: "tc1", delta: "d" }), { responseId: "r", toolIndexById: new Map([["tc1", undefined]]) });

// tool-call
resp(ev("tool-call", { toolCallId: "tc9", toolName: "fn", input: { a: 1 } }), {});
resp(ev("tool-call", { toolCallId: "tc9", input: "raw-string" }), {});
resp(ev("tool-call", { toolCallId: "tc9" }), {});
resp(ev("tool-call", { toolCallId: "tc9", input: null }), {});
resp(ev("tool-call", { toolCallId: "tc9", input: [1, 2] }), {});
resp(ev("tool-call", { toolCallId: "tc1", toolName: "dup" }), MID());
resp(ev("tool-call", { toolName: "no-id" }), {});
resp(ev("tool-call", { toolCallId: "x", input: { nested: { deep: [1, "a", null] } } }), {});
resp(ev("tool-call", { toolCallId: "x", input: true }), {});
resp(ev("tool-call", { toolCallId: "x", input: 5 }), {});
resp(ev("tool-call", { toolCallId: undefined, toolName: "u" }), { responseId: "r", toolIndexById: new Map([[undefined, 0]]), openTools: new Set(), chunkIndex: 0 });
resp(ev("tool-call", { toolCallId: "x" }), { responseId: "r", toolIndexById: {} });
resp(ev("tool-call", { toolCallId: "x" }), { responseId: "r" });

// finish-step
for (const r of ["stop", "length", "tool-calls", "tool_use", "content-filter", "error", "weird", "", null, undefined, 5, { x: 1 }]) resp(ev("finish-step", { finishReason: r }), MID());
resp(ev("finish-step", { finishReason: "stop", usage: { inputTokens: 3, outputTokens: 4 } }), MID());
resp(ev("finish-step", { finishReason: "stop", usage: 0 }), MID());
resp(ev("finish-step"), MID());

// finish
resp(ev("finish"), {});
resp(ev("finish", { finishReason: "length" }), {});
resp(ev("finish", { totalUsage: { inputTokens: 10, outputTokens: 5, totalTokens: 20, inputTokenDetails: { cacheReadTokens: 2, cacheWriteTokens: 1 } } }), {});
resp(ev("finish", { totalUsage: { inputTokens: 10 } }), {});
resp(ev("finish", { totalUsage: { inputTokens: "x", outputTokens: "y" } }), {});
resp(ev("finish"), { responseId: "r", created: 1, model: "m", usage: { inputTokens: 1, outputTokens: 2 } });
resp(ev("finish", { totalUsage: { inputTokens: 9 }, finishReason: "tool_use" }), { responseId: "r", created: 1, model: "m", finishReason: "stop" });
resp(ev("finish", { finishReason: { weird: true } }), {});
resp(ev("finish", { finishReason: 5 }), {});
resp(ev("finish", { totalUsage: null }), { responseId: "r", usage: { inputTokens: 7, outputTokens: 8 } });
resp(ev("finish", { totalUsage: { inputTokens: 1, outputTokens: 1, totalTokens: "notnum" } }), {});
resp(ev("finish", { totalUsage: "str" }), {});
resp(ev("finish", { totalUsage: [1, 2] }), {});
resp(ev("finish", { totalUsage: { inputTokenDetails: { cacheReadTokens: 4 } } }), {});
resp(ev("finish", { finishReason: "stop" }), { responseId: "r", created: 1, model: "m", finishReason: { obj: 1 } });

// error
resp(ev("error", { error: "boom" }), {});
resp(ev("error", { error: { code: 1, msg: "x" } }), {});
resp(ev("error", { message: "msg-only" }), {});
resp(ev("error"), {});
resp(ev("error", { error: null, message: "via-msg" }), {});
resp(ev("error", { error: 42 }), {});
resp(ev("error", { error: [1] }), {});
resp(ev("error", { error: { a: 1 } }), MID());

// sequences via state
resp(ev("reasoning-delta", { text: "r" }), { responseId: "r", created: 1, model: "m", chunkIndex: 1, openText: true });
resp(ev("tool-input-delta", { id: "t9", delta: "more" }), { responseId: "r", created: 1, model: "m", chunkIndex: 1, toolIndex: 1, toolIndexById: new Map([["t9", 0]]), openTools: new Set(["t9"]) });
resp(ev("finish", { finishReason: "ignored" }), { responseId: "r", created: 1, model: "m", finishReason: "tool_calls", usage: { inputTokens: 3, outputTokens: 4, totalTokens: 7 } });
resp(ev("start"), { responseId: "r", created: 1, model: "m" });
resp(ev("text-delta", { text: "x" }), { responseId: "r", created: 1, model: "m", chunkIndex: 0, toolIndex: 0, toolIndexById: new Map(), openTools: new Set() });

for (const [c, s, e] of cases) {
  let got, want, gerr, werr;
  try { got = rust.commandCodeToOpenAIResponse(c, s, e);
      if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) }; } catch (err) { gerr = err; }
  try { want = oracle.commandCodeToOpenAIResponse(c, s, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify([c, s]).slice(0, 200));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
