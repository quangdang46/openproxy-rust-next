// Fuzz parity: rust index.cjs vs oracle.mjs — seeded random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const rval = (depth = 0) => {
  const r = rnd();
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "hi", "content", "reasoning_content", "reasoning", "tool_calls", "index", "id", "function", "name", "arguments", "finish_reason", "stop", "length", "tool_calls", "chatcmpl-x", "data:", "[DONE]", "{}", "true", false]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const keys = ["content", "reasoning_content", "reasoning", "tool_calls", "index", "id", "function", "name", "arguments", "finish_reason", "delta", "choices", "usage", "prompt_tokens", "completion_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "prompt_tokens_details", "cached_tokens", "cache_creation_tokens", "model", "message", "tool_calls", "toolNameMap", "_toolNameMap", "messageStartSent", "messageId", "nextBlockIndex", "textBlockStarted", "textBlockClosed", "textBlockIndex", "thinkingBlockStarted", "thinkingBlockIndex", "toolCalls", "toolArgBuffers", "usage", "finishReason", "a", "b"];
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(keys)] = rval(depth + 1);
  return o;
};
const rmap = () => {
  const r = rnd();
  if (r < 0.5) return new Map();
  const m = new Map();
  const n = Math.floor(rnd() * 3);
  for (let i = 0; i < n; i++) m.set(pick([0, 1, 2, "0", "k", "san", null]), rval(1));
  return m;
};
const rstate = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, 5, "s", true, false]);
  // arrays excluded (named-prop wire limitation; adapter delegates)
  const o = {};
  if (rnd() < 0.7) o.toolCalls = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.4) o.toolArgBuffers = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.4) o.toolNameMap = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.6) o.messageStartSent = pick([true, false, 1, null]);
  if (rnd() < 0.5) o.messageId = pick(["m", "msg_1", 0, null]);
  if (rnd() < 0.5) o.model = pick(["mm", "kiro", 0, null]);
  if (rnd() < 0.5) o.nextBlockIndex = pick([0, 1, 3, "0", "s", {}, null]);
  if (rnd() < 0.3) o.textBlockStarted = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.textBlockClosed = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.textBlockIndex = pick([0, 1, "x", {}, null]);
  if (rnd() < 0.3) o.thinkingBlockStarted = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.thinkingBlockIndex = pick([0, 1, "x", {}, null]);
  if (rnd() < 0.3) o.usage = pick([{ input_tokens: 3, output_tokens: 4 }, "str", [1], null, 5]);
  if (rnd() < 0.3) o.finishReason = pick(["stop", "length", null]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: "x" }, { now: undefined }, {}, null]);
const rchunk = () => {
  const r = rnd();
  if (r < 0.15) return pick([5, true, "plain", "data:{\"a\":1}", "[DONE]", "data: [DONE]", "not json", "  ", [1, 2], null, undefined, ""]);
  const o = {};
  const t = pick(["stop", "length", "tool_calls", "content_filter", "weird", 5, null]);
  if (rnd() < 0.7) o.choices = Array.from({ length: Math.floor(rnd() * 3) }, () => {
    const c = {};
    if (rnd() < 0.8) c.delta = rval(1);
    if (rnd() < 0.5) c.finish_reason = t;
    if (rnd() < 0.3) c.index = pick([0, 1, "x", null]);
    return c;
  });
  if (rnd() < 0.2) o.choices = pick(["s", 5, null, {}]);
  if (rnd() < 0.4) o.id = pick(["chatcmpl-abc", "chatcmpl-x", "chat", "", 5, null]);
  if (rnd() < 0.4) o.model = pick(["m", "kiro", 0, null]);
  if (rnd() < 0.3) o.usage = pick([{ prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: 2, prompt_tokens_details: { cached_tokens: 3 } }, "s", [], null, 5]);
  const keys = ["content", "reasoning_content", "reasoning", "tool_calls", "finish_reason", "index", "id", "function", "name", "arguments", "delta", "choices", "usage", "model", "a", "b"];
  for (let i = 0; i < Math.floor(rnd() * 4); i++) o[pick(keys)] = rval(1);
  return o;
};
const rdata = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 5, "s", true, [1], {}]);
  const o = {};
  if (rnd() < 0.6) o.choices = Array.from({ length: Math.floor(rnd() * 2) }, () => {
    const c = {};
    if (rnd() < 0.7) c.message = rval(1);
    if (rnd() < 0.5) c.finish_reason = pick(["stop", "length", "tool_calls", "weird", 5, null]);
    return c;
  });
  if (rnd() < 0.3) o.choices = pick(["s", 5, null, {}]);
  if (rnd() < 0.4) o.model = pick(["m", "kiro", 0, null]);
  if (rnd() < 0.4) o.usage = pick([{ prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: 2, prompt_tokens_details: { cached_tokens: 3, cache_creation_tokens: 4 } }, "s", [], null, 5]);
  if (rnd() < 0.3) o.toolNameMap = pick([rmap(), {}, 5, "s", null]);
  if (rnd() < 0.3) o._toolNameMap = pick([rmap(), {}, 5, "s", null]);
  const keys = ["content", "tool_calls", "message", "finish_reason", "index", "id", "function", "name", "arguments", "choices", "usage", "model", "toolNameMap", "a", "b"];
  for (let i = 0; i < Math.floor(rnd() * 4); i++) o[pick(keys)] = rval(1);
  return o;
};

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
const ser = (v) => JSON.stringify(v, (k, x) => x instanceof Map ? { $map: [...x] } : x instanceof Set ? { $set: [...x] } : x);
for (let i = 0; i < N; i++) {
  const which = rnd() < 0.7 ? "kiroToClaudeResponse" : "kiroToClaudeNonStreaming";
  const args = which === "kiroToClaudeResponse" ? [rchunk(), rstate(), rent()] : [rdata(), rent()];
  let got, want, gerr, werr;
  try {
    got = rust[which](...args);
    if (which === "kiroToClaudeResponse" && got && typeof got === "object") {
      got = { response: revive(got.response), state: revive(got.state) };
    } else if (which === "kiroToClaudeNonStreaming" && got && typeof got === "object") {
      got = revive(got);
    }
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
