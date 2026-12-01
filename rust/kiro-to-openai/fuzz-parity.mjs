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
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "hi", "assistantResponseEvent", "reasoningContentEvent", "toolUseEvent", "messageStopEvent", "usageEvent", "done", "data:", "event:", "chat.completion.chunk", "function", "stop", "tool_calls", true, false]);
  if (r < 0.55) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const keys = ["object", "choices", "delta", "tool_calls", "function", "name", "event", "_eventType", "assistantResponseEvent", "reasoningContentEvent", "toolUseEvent", "messageStopEvent", "usageEvent", "content", "text", "toolUseId", "input", "usage", "responseId", "created", "model", "chunkIndex", "hadToolUse", "finishReason", "inputTokens", "outputTokens", "cache_read_input_tokens", "cachedTokens", "cached_tokens", "cache_creation_input_tokens", "a", "b"];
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
  if (rnd() < 0.5) o.model = pick(["m", "kiro", 0, null]);
  if (rnd() < 0.5) o.chunkIndex = pick([0, 1, 3, "0", {}, null]);
  if (rnd() < 0.3) o.hadToolUse = pick([true, false, 1, null]);
  if (rnd() < 0.3) o.finishReason = pick(["stop", "tool_calls", null]);
  if (rnd() < 0.3) o.usage = pick([{ inputTokens: 3, outputTokens: 4 }, "str", [1], null]);
  if (rnd() < 0.3) o.toolNameMap = pick([new Map([["san", "real"], ["x", "y"]]), new Map(), {}, 5, "s", null]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: "x" }, { now: undefined }, {}, null]);
const rchunk = () => {
  const r = rnd();
  if (r < 0.3) {
    // SSE-ish strings
    const inner = {};
    const t = pick(["assistantResponseEvent", "reasoningContentEvent", "toolUseEvent", "messageStopEvent", "usageEvent", "done", "unknown", "", 5]);
    inner[t] = rval(1);
    const s = JSON.stringify(inner);
    return pick([
      `event:${t}\ndata:${s}`,
      `data:${s}`,
      `:event-type:${t}\ndata:${s}\n:content-type:application/json`,
      `  data:${s}  `,
      s,
      `data:${s}\ndata:${JSON.stringify(rval(1))}`,
      `event:${t}\nevent:other\ndata:${s}`,
      "data:not-json{{{",
      "",
      "\n\n",
      ": comment\n: another",
    ]);
  }
  if (r < 0.45) {
    // OpenAI-shaped chunk
    const o = { object: pick(["chat.completion.chunk", "chat.completion.chunk", "other", 5, null]) };
    if (rnd() < 0.8) {
      o.choices = Array.from({ length: Math.floor(rnd() * 3) }, () => {
        const c = {};
        if (rnd() < 0.7) c.delta = { tool_calls: Array.from({ length: Math.floor(rnd() * 3) }, () => ({ function: { name: pick(["san", "other", "", 5, null]) } })) };
        return c;
      });
    }
    if (rnd() < 0.2) o.choices = pick(["str", 5, null, {}]);
    return o;
  }
  if (r < 0.55) return pick([5, true, [1, 2], "plain", "data:{\"a\":1}"]);
  const o = {};
  if (rnd() < 0.7) o.event = pick(["assistantResponseEvent", "toolUseEvent", "usageEvent", "messageStopEvent", "done", "x", 5, null]);
  const keys = ["assistantResponseEvent", "reasoningContentEvent", "toolUseEvent", "messageStopEvent", "usageEvent", "content", "text", "toolUseId", "name", "input", "usage", "inputTokens", "outputTokens", "cache_read_input_tokens", "cachedTokens", "cached_tokens", "cache_creation_input_tokens", "object", "choices", "delta", "tool_calls", "function", "_eventType", "event"];
  for (let i = 0; i < Math.floor(rnd() * 5); i++) o[pick(keys)] = rval(1);
  return o;
};

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const args = [rchunk(), rstate(), rent()];
  let got, want, gerr, werr;
  try { got = rust.kiroToOpenAIResponse(...args);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) }; } catch (e) { gerr = e; }
  try { want = oracle.kiroToOpenAIResponse(...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 8) fails.push({ args: JSON.stringify(args, (k, v) => v instanceof Map ? { $map: [...v] } : v).slice(0, 260), gerr: String(gerr?.message ?? "").slice(0, 140), werr: String(werr?.message ?? "").slice(0, 140), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
