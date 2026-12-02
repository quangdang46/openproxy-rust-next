// Fuzz parity: rust index.cjs vs oracle.mjs — seeded random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

let seed = 0x51f15e;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const KEYS_A = ["content", "reasoning_content", "reasoning", "reasoning_details", "tool_calls", "index", "id", "function", "name", "arguments", "finish_reason", "delta", "choices", "usage", "prompt_tokens", "completion_tokens", "input_tokens", "output_tokens", "input_tokens_details", "cached_tokens", "output_tokens_details", "reasoning_tokens", "prompt_tokens_details", "cache_read_input_tokens", "model", "role", "a", "b"];
const KEYS_B = ["type", "event", "data", "item", "item_id", "delta", "arguments", "call_id", "name", "id", "response", "usage", "input_tokens", "output_tokens", "prompt_tokens", "completion_tokens", "input_tokens_details", "cached_tokens", "cache_creation_input_tokens", "error", "message", "code", "a", "b"];
const rval = (depth = 0, keys = KEYS_A) => {
  const r = rnd();
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "hi", "content", "reasoning_content", "tool_calls", "index", "id", "function", "name", "arguments", "finish_reason", "stop", "length", "tool_calls", "chatcmpl-x", "response.output_text.delta", "response.output_item.added", "response.function_call_arguments.delta", "response.output_item.done", "response.completed", "response.done", "error", "response.failed", "response.reasoning_summary_text.delta", "custom_tool_call", "function_call", "exec", "get_weather", "{\"a\":1}", "{}", "raw {", true, false]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1, keys));
  const o = {};
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(keys)] = rval(depth + 1, keys);
  return o;
};
const rmap = () => {
  const r = rnd();
  if (r < 0.4) return new Map();
  const m = new Map();
  const n = Math.floor(rnd() * 3);
  for (let i = 0; i < n; i++) m.set(pick([0, 1, 2, "0", "i1", "k", "fc_1", "call_1", null]), rval(1));
  return m;
};
const rset = () => {
  const r = rnd();
  if (r < 0.4) return new Set();
  const s = new Set();
  const n = Math.floor(rnd() * 3);
  for (let i = 0; i < n; i++) s.add(pick([0, 1, "0", "exec", "f", "get_weather", null, {}]));
  return s;
};
const rbucket = () => {
  const r = rnd();
  if (r < 0.75) return {};
  return pick([rmap(), "s", 5, null, []]);
};
const rstateA = () => {
  const r = rnd();
  if (r < 0.12) return pick([null, 5, "s", true]);
  const o = {};
  if (rnd() < 0.8) o.started = pick([true, false, 1, null]);
  if (rnd() < 0.6) o.responseId = pick(["resp_x", "r", 0, null]);
  if (rnd() < 0.6) o.created = pick([1700000000, 0, "s", null]);
  if (rnd() < 0.6) o.seq = pick([0, 1, "s", {}, null]);
  if (rnd() < 0.3) o.reasoningId = pick(["rs_r_0", null, 0]);
  if (rnd() < 0.3) o.reasoningIndex = pick([0, 1, "s", null]);
  if (rnd() < 0.3) o.reasoningBuf = pick(["", "a", 5, null]);
  if (rnd() < 0.3) o.reasoningDone = pick([true, false, 1]);
  if (rnd() < 0.3) o.reasoningPartAdded = pick([true, false]);
  if (rnd() < 0.3) o.inThinking = pick([true, false, 1]);
  for (const k of ["msgItemAdded", "msgContentAdded", "msgTextBuf", "msgItemDone", "funcNames", "funcCallIds", "funcItemAdded", "funcArgsBuf", "funcItemDone", "funcArgsDone"]) {
    if (rnd() < 0.35) o[k] = rbucket();
    else if (rnd() < 0.5) {
      const b = {};
      const n = Math.floor(rnd() * 3);
      for (let i = 0; i < n; i++) b[pick(["0", "1", "2", "k", "-1", "s"])] = pick([true, "x", 5, null, "{}", "c1"]);
      o[k] = b;
    }
  }
  if (rnd() < 0.4) o.completedOutputItems = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.3) o.completedSent = pick([true, false, 1]);
  if (rnd() < 0.3) o.responsesUsage = pick([{ input_tokens: 1, output_tokens: 2, total_tokens: 3 }, null, "s", 5]);
  if (rnd() < 0.3) o.completionPending = pick([true, false]);
  if (rnd() < 0.4) o.targetFormat = pick(["openai", "claude", "gemini", 5, null]);
  if (rnd() < 0.4) o.customToolNames = pick([rset(), {}, 5, "s", null]);
  return o;
};
const rstateB = () => {
  const r = rnd();
  if (r < 0.12) return pick([null, 5, "s", true]); // [] excluded: named-prop-on-array wire limitation
  const o = {};
  if (rnd() < 0.8) o.started = pick([true, false, 1, null]);
  if (rnd() < 0.6) o.chatId = pick(["chatcmpl-abc", "", 0, null]);
  if (rnd() < 0.6) o.created = pick([1700000000, 0, "s", null]);
  if (rnd() < 0.6) o.toolCallIndex = pick([0, 1, 3, "x", {}, null]);
  if (rnd() < 0.4) o.currentToolCallId = pick(["c1", "call_1", null, 0, ""]);
  if (rnd() < 0.5) o.respToolChatIndex = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.5) o.respToolArgsEmitted = pick([rset(), {}, 5, "s", null]);
  if (rnd() < 0.3) o.finishReasonSent = pick([true, false, 1]);
  if (rnd() < 0.3) o.usage = pick([{ input_tokens: 1, output_tokens: 2 }, "s", [], null, 5, rmap()]);
  if (rnd() < 0.4) o.model = pick(["m", "kiro", 0, null]);
  if (rnd() < 0.3) o.error = pick([{ message: "e" }, "s", null, 5]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: "x" }, { now: undefined }, { now: null }, {}, null, 5]);
const rchunkA = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, "", false, undefined, 5, "s", [], true, {}]);
  const o = {};
  if (rnd() < 0.5) o.id = pick(["chatcmpl-abc", "chatcmpl-x", "chat", "", 5, null]);
  const t = pick(["stop", "length", "tool_calls", "weird", 5, null, ""]);
  const nchoices = Math.floor(rnd() * 3);
  if (rnd() < 0.15) o.choices = pick(["s", 5, null, {}]);
  else o.choices = Array.from({ length: nchoices }, () => {
    const c = {};
    if (rnd() < 0.85) c.delta = rval(1, KEYS_A);
    if (rnd() < 0.5) c.finish_reason = t;
    if (rnd() < 0.4) c.index = pick([0, 1, 2, "x", "k", -1, 2.7, null]);
    return c;
  });
  if (rnd() < 0.4) o.usage = pick([
    { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: { cached_tokens: 3 }, completion_tokens_details: { reasoning_tokens: 1 } },
    { input_tokens: 7, output_tokens: 3, input_tokens_details: { cached_tokens: 2 } },
    { prompt_tokens: 0, completion_tokens: 0 }, "s", [], null, 5,
    rval(1, KEYS_A),
  ]);
  const keys = ["content", "reasoning_content", "reasoning", "tool_calls", "index", "id", "function", "name", "arguments", "finish_reason", "delta", "choices", "usage", "model", "a", "b"];
  for (let i = 0; i < Math.floor(rnd() * 4); i++) o[pick(keys)] = rval(1, KEYS_A);
  return o;
};
const rchunkB = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, "", false, undefined, 5, "s", [], true]);
  const types = ["response.output_text.delta", "response.output_text.done", "response.output_item.added", "response.output_item.done", "response.function_call_arguments.delta", "response.custom_tool_call_input.delta", "response.completed", "response.done", "error", "response.failed", "response.reasoning_summary_text.delta", "response.created", "response.in_progress", "weird", "", null];
  const o = {};
  const ty = pick(types);
  if (rnd() < 0.7) o.type = ty; else if (rnd() < 0.5) o.event = ty;
  if (rnd() < 0.4) o.data = rval(1, KEYS_B);
  // sprinkle payload fields at top level (data = chunk fallback)
  for (const k of ["delta", "item", "item_id", "arguments", "call_id", "name", "id", "response", "error", "usage"]) {
    if (rnd() < 0.3) o[k] = rval(1, KEYS_B);
  }
  const keys = ["type", "event", "data", "item", "item_id", "delta", "arguments", "call_id", "name", "id", "response", "usage", "error", "message", "a", "b"];
  for (let i = 0; i < Math.floor(rnd() * 4); i++) o[pick(keys)] = rval(1, KEYS_B);
  return o;
};
const ser = (v) => JSON.stringify(v, (k, x) => x instanceof Map ? { $map: [...x] } : x instanceof Set ? { $set: [...x] } : x);

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const which = rnd() < 0.5 ? "openaiToOpenAIResponsesResponse" : "openaiResponsesToOpenAIResponse";
  const args = which === "openaiToOpenAIResponsesResponse"
    ? [rchunkA(), rstateA()]
    : [rchunkB(), rstateB(), rent()];
  let got, want, gerr, werr;
  try {
    got = rust[which](...args);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) };
  } catch (e) { gerr = e; }
  try { want = oracle[which](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 8) fails.push({ which, args: ser(args).slice(0, 300), gerr: String(gerr?.message ?? "").slice(0, 160), werr: String(werr?.message ?? "").slice(0, 160), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
