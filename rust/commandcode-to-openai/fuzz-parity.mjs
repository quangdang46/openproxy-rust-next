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
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "hi", "stop", "length", "tool-calls", "content-filter", "error", "data:", "[DONE]", true, false, "fn", "tc1"]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const keys = ["type", "text", "delta", "id", "toolCallId", "toolName", "input", "inputTextDelta", "finishReason", "usage", "totalUsage", "error", "message", "model", "object", "inputTokens", "outputTokens", "totalTokens", "inputTokenDetails", "cacheReadTokens", "cacheWriteTokens", "a", "b"];
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(keys)] = rval(depth + 1);
  return o;
};
const rstate = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, 5, "s", true, false]);
  // arrays excluded (named-prop wire limitation; adapter delegates)
  const o = {};
  if (rnd() < 0.6) o.responseId = pick(["chatcmpl-x", "r", 0, null]);
  if (rnd() < 0.5) o.created = pick([1, 1700000000, "x", null]);
  if (rnd() < 0.5) o.model = pick(["m", "commandcode", 0, null]);
  if (rnd() < 0.5) o.chunkIndex = pick([0, 1, 3, "0", {}, null]);
  if (rnd() < 0.5) o.toolIndex = pick([0, 2, "7", {}, null, undefined]);
  if (rnd() < 0.5) o.toolIndexById = pick([new Map(), new Map([["tc1", 0], ["t2", 1]]), new Map([[1, 0]]), {}, 5, null]);
  if (rnd() < 0.4) o.openTools = pick([new Set(), new Set(["tc1"]), {}, 5, null]);
  if (rnd() < 0.3) o.openText = pick([true, false, 1]);
  if (rnd() < 0.3) o.finishReason = pick(["stop", "tool_calls", { x: 1 }, null]);
  if (rnd() < 0.3) o.usage = pick([{ inputTokens: 1, outputTokens: 2 }, null]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: 0 }, { now: -1 }, { now: 1.5 }, { now: "x" }, { now: null }, {}, null, 5]);
const rchunk = () => {
  const r = rnd();
  if (r < 0.12) return pick([null, 0, "", false, 5, "s", true]);
  if (r < 0.3) {
    // string chunk: JSON of a random event-ish object
    const inner = {};
    const t = pick(["text-delta", "reasoning-delta", "tool-input-start", "tool-input-delta", "tool-call", "finish-step", "finish", "error", "start", "unknown", "", 5]);
    inner.type = t;
    const keys = ["text", "delta", "id", "toolCallId", "toolName", "input", "inputTextDelta", "finishReason", "usage", "totalUsage", "error", "message", "model"];
    for (let i = 0; i < Math.floor(rnd() * 4); i++) inner[pick(keys)] = rval(1);
    const s = JSON.stringify(inner);
    return pick([s, "data: " + s, "  " + s + "  ", "data:" + s, s + " extra"]);
  }
  const o = {};
  if (rnd() < 0.7) o.type = pick(["text-delta", "reasoning-delta", "tool-input-start", "tool-input-delta", "tool-call", "finish-step", "finish", "error", "start", "unknown", "", 5, null]);
  const keys = ["text", "delta", "id", "toolCallId", "toolName", "input", "inputTextDelta", "finishReason", "usage", "totalUsage", "error", "message", "model", "object"];
  for (let i = 0; i < Math.floor(rnd() * 5); i++) o[pick(keys)] = rval(1);
  if (rnd() < 0.1) o.object = "chat.completion.chunk";
  return o;
};

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const args = [rchunk(), rstate(), rent()];
  let got, want, gerr, werr;
  try { got = rust.commandCodeToOpenAIResponse(...args);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) }; } catch (e) { gerr = e; }
  try { want = oracle.commandCodeToOpenAIResponse(...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 8) fails.push({ args: JSON.stringify(args, (k, v) => v instanceof Map ? { $map: [...v] } : v instanceof Set ? { $set: [...v] } : v).slice(0, 260), gerr: String(gerr?.message ?? "").slice(0, 140), werr: String(werr?.message ?? "").slice(0, 140), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
