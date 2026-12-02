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
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "hi", "text", "text_delta", "thinking_delta", "input_json_delta", "tool_use", "image", "message_start", "message_stop", "message_delta", "content_block_start", "content_block_delta", "content_block_stop", "end_turn", "max_tokens", "tool_use", "stop_sequence", "refusal", "function", true, false]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const keys = ["type", "index", "delta", "partial_json", "text", "thinking", "stop_reason", "stop_details", "explanation", "message", "id", "model", "usage", "content_block", "input_tokens", "output_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "name", "messageId", "toolCallIndex", "textBlockStarted", "thinkingBlockStarted", "serverToolBlockIndex", "finishReasonSent", "finishReason", "a", "b"];
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(keys)] = rval(depth + 1);
  return o;
};
const rstate = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, 5, "s", true, false]);
  // arrays excluded (named-prop wire limitation; adapter delegates)
  const o = {};
  if (rnd() < 0.6) o.messageId = pick(["msg_1", "chatcmpl-x", "msg_", 0, null]);
  if (rnd() < 0.5) o.model = pick(["claude-x", "m", 0, null]);
  if (rnd() < 0.5) o.toolCalls = pick([new Map([[0, { index: 0, id: "t", type: "function", function: { name: "f", arguments: "" } }]]), new Map(), {}, 5, "s", null]);
  if (rnd() < 0.4) o.toolNameMap = pick([new Map([["san", "real"]]), new Map(), {}, 5, "s", null]);
  if (rnd() < 0.4) o.toolCallIndex = pick([0, 1, 3, "0", {}, null]);
  if (rnd() < 0.3) o.usage = pick([{ input_tokens: 3, output_tokens: 4, prompt_tokens: 9 }, "str", [1], null, 5]);
  if (rnd() < 0.3) o.finishReason = pick(["stop", "length", null]);
  if (rnd() < 0.3) o.finishReasonSent = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.textBlockStarted = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.thinkingBlockStarted = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.serverToolBlockIndex = pick([0, 1, "0", {}, null]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: "x" }, { now: undefined }, {}, null]);
const rchunk = () => {
  const r = rnd();
  if (r < 0.2) return pick([5, true, "plain", "data:{\"a\":1}", [1, 2], null, undefined]);
  const o = {};
  const t = pick(["message_start", "message_stop", "message_delta", "content_block_start", "content_block_delta", "content_block_stop", "bogus", "", 5, null]);
  o.type = t;
  if (rnd() < 0.8) {
    const keys = ["message", "index", "delta", "content_block", "partial_json", "text", "thinking", "stop_reason", "stop_details", "explanation", "id", "model", "usage", "input_tokens", "output_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "name", "type"];
    for (let i = 0; i < Math.floor(rnd() * 4); i++) o[pick(keys)] = rval(1);
  }
  // occasionally nest a plausible message
  if (t === "message_start" && rnd() < 0.5) o.message = { id: pick(["m1", "msg_", 0, null]), model: pick(["cm", 5, null]), usage: pick([{ input_tokens: 1, cache_read_input_tokens: 2, output_tokens: 3 }, "s", null]) };
  if (t === "content_block_delta" && rnd() < 0.5) o.delta = { type: pick(["text_delta", "thinking_delta", "input_json_delta", "x"]), text: pick(["hi", "", 5, null]), thinking: pick(["th", 5, null]), partial_json: pick(["{\"a\":", "x", 5, null]) };
  if (t === "content_block_start" && rnd() < 0.5) o.content_block = { type: pick(["text", "tool_use", "image", "thinking", null]), id: pick(["t1", 5, null]), name: pick(["san", "raw", 5, null]) };
  if (t === "message_delta" && rnd() < 0.5) { o.delta = { stop_reason: pick(["end_turn", "max_tokens", "tool_use", "refusal", "weird", null]), stop_details: pick([{ explanation: "x" }, null, "s"]) }; if (rnd() < 0.5) o.usage = pick([{ output_tokens: 1, input_tokens: 2 }, "s", null]); }
  return o;
};

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const args = [rchunk(), rstate(), rent()];
  let got, want, gerr, werr;
  try { got = rust.claudeToOpenAIResponse(...args);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) }; } catch (e) { gerr = e; }
  try { want = oracle.claudeToOpenAIResponse(...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 8) fails.push({ args: JSON.stringify(args, (k, v) => v instanceof Map ? { $map: [...v] } : v).slice(0, 300), gerr: String(gerr?.message ?? "").slice(0, 160), werr: String(werr?.message ?? "").slice(0, 160), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
