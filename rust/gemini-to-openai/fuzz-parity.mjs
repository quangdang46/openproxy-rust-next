// Fuzz parity: rust index.cjs vs oracle.mjs — seeded random inputs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let seed = 0x85ebca6b;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const rval = (depth = 0) => {
  const r = rnd();
  if (depth > 3 || r < 0.35) return pick([null, 0, 1, -1, 2.5, "", "x", "text", "STOP", "MAX_TOKENS", "SAFETY", "tool_calls", true, false, "image/png", "aGk="]);
  if (r < 0.6) return Array.from({ length: Math.floor(rnd() * 4) }, () => rval(depth + 1));
  const o = {};
  const keys = ["text", "thought", "thoughtSignature", "thought_signature", "functionCall", "inlineData", "inline_data", "name", "args", "id", "mimeType", "mime_type", "data", "parts", "content", "candidates", "finishReason", "usageMetadata", "responseId", "modelVersion", "response", "messageId", "model", "functionIndex", "geminiToolCallCount", "pendingThoughtSignature", "sessionId", "usage", "finishReason", "promptTokenCount", "candidatesTokenCount", "totalTokenCount", "cachedContentTokenCount", "thoughtsTokenCount", "a", "b"];
  const n = Math.floor(rnd() * 5);
  for (let i = 0; i < n; i++) o[pick(keys)] = rval(depth + 1);
  return o;
};
const rstate = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, 5, "s", true, false]);
  // arrays excluded (named-prop wire limitation; adapter delegates)
  const o = {};
  if (rnd() < 0.6) o.messageId = pick(["m", 0, null, "pre"]);
  if (rnd() < 0.4) o.model = pick(["mod", "gemini", 0, null]);
  if (rnd() < 0.3) o.functionIndex = pick([0, 2, "x", null, {}]);
  if (rnd() < 0.3) o.geminiToolCallCount = pick([0, 1, "x", null]);
  if (rnd() < 0.3) o.pendingThoughtSignature = pick(["ps", null, 5]);
  if (rnd() < 0.3) o.sessionId = pick(["sess", null, 7]);
  if (rnd() < 0.2) o.toolNameMap = pick([null, 5, "s"]);
  if (rnd() < 0.2) o.usage = pick([{ u: 1 }, null]);
  if (rnd() < 0.2) o.finishReason = pick(["old", null]);
  return o;
};
const rent = () => pick([{ now: 1700000000000 }, { now: 0 }, { now: -1 }, { now: 1.5 }, { now: "x" }, { now: null }, {}, null, 5]);
const rchunk = () => {
  const r = rnd();
  if (r < 0.15) return pick([null, 0, "", false, 5, "s", true, {}]);
  const inner = { candidates: [rval(1)] };
  if (rnd() < 0.4) inner.usageMetadata = rval(1);
  if (rnd() < 0.4) inner.responseId = pick(["rid", 5, null]);
  if (rnd() < 0.4) inner.modelVersion = pick(["mv", 7, null]);
  if (rnd() < 0.3) return { usageMetadata: rval(1), candidates: inner.candidates };
  return rnd() < 0.7 ? { response: inner } : inner;
};

const N = Number(process.argv[2] || 20000);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const args = [rchunk(), rstate(), rent()];
  let got, want, gerr, werr;
  try { got = rust.geminiToOpenAIResponse(...args); } catch (e) { gerr = e; }
  try { want = oracle.geminiToOpenAIResponse(...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    fail++;
    if (fails.length < 8) fails.push({ args: JSON.stringify(args).slice(0, 220), gerr: String(gerr?.message ?? "").slice(0, 140), werr: String(werr?.message ?? "").slice(0, 140), e: e.message.slice(0, 200) });
  }
}
console.log(`fuzz: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
