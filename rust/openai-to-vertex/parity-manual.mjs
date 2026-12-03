// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// args: [model, body, stream, credentials, entropy]
//   entropy = { now, uuids[], rands[], thoughtSigs{}, maxOutput }
//   (same contract as rust/openai-to-gemini-request — vertex delegates to
//   the gemini port then post-processes the Gemini body)
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { getCapabilitiesForModel } = await import(
  "../../js/9router/open-sse/providers/capabilities.js"
);

const NOW = 1767225600000; // 2026-01-01T00:00:00.000Z
const UUIDS = [
  "11111111-2222-4333-8444-555555555555",
  "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
  "01234567-89ab-4cde-8f01-23456789abcd",
];
const RANDS = [0.1, 0.9, 0.5];
const maxOutputFor = (model) => {
  try {
    return getCapabilitiesForModel(null, model)?.maxOutput;
  } catch {
    return undefined;
  }
};
const E = (over = {}) => ({
  now: NOW,
  uuids: [...UUIDS],
  rands: [...RANDS],
  thoughtSigs: {},
  maxOutput: undefined,
  ...over,
});
const EO = (model, over = {}) => E({ maxOutput: maxOutputFor(model), ...over });

// revive() — same marker normalization as sibling harnesses.
const single = (v, key) => v !== null && typeof v === "object" && !Array.isArray(v)
  && Object.keys(v).length === 1 && key in v;
const fromUnits = (units) => {
  let out = "";
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192));
  return out;
};
const isPlain = (v) => {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return false;
  const p = Object.getPrototypeOf(v);
  return p === Object.prototype || p === null;
};
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : isPlain(v)
    ? (single(v, "$undefined") ? undefined
      : single(v, "$utf16") ? fromUnits(v.$utf16)
      : single(v, "$num") ? Number(v.$num)
      : single(v, "$bigint") ? BigInt(v.$bigint)
      : single(v, "$date") ? new Date(v.$date)
      : single(v, "$bytes") ? Uint8Array.from(v.$bytes)
      : single(v, "$buffer") ? Buffer.from(v.$buffer)
      : single(v, "$map") ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, "$set") ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;
const norm = (v) => revive(v);

let pass = 0, fail = 0;
const cases = [];
const a = (...args) => cases.push(["openaiToVertexRequest", ...args]);

const userMsg = (content) => ({ messages: [{ role: "user", content }] });

// ---- body/model/stream edges ----
for (const body of [null, undefined, 5, "s", true, [], {}, { messages: null }, { messages: 0 }, { messages: "ab" }, { messages: {} }, { messages: [5, true, "x", {}] }, { messages: [null] }])
  a("m", body, true, null, E());
for (const model of [null, undefined, 5, "", "gemini-2.5-pro", "gemini-3-pro", "claude-sonnet-4-5", "gpt-5"])
  a(model, userMsg("hi"), true, null, EO(model));
for (const stream of [true, false, 0, "x", null, undefined, {}])
  a("gemini-2.5-pro", userMsg("hi"), stream, null, EO("gemini-2.5-pro"));

// ---- entropy edges ----
a("gemini-2.5-pro", userMsg("hi"), true, null, { now: NOW });
a("gemini-2.5-pro", userMsg("hi"), true, null, {});
a("gemini-2.5-pro", userMsg("hi"), true, null, null);
a("gemini-2.5-pro", userMsg("hi"), true, null, "x");
a("gemini-2.5-pro", userMsg("hi"), true, null, { now: "bad", uuids: "u" });

// ---- credentials variety (deterministic via entropy uuids) ----
for (const cred of [null, undefined, 5, "s", [], {}, { _clientSessionId: "12345" }, { _clientSessionId: "sess-abc" }, { apiKey: "k", projectId: "p" }])
  a("gemini-2.5-pro", userMsg("hi"), true, cred, EO("gemini-2.5-pro"));

// ---- conversation shapes: system/user/assistant merges ----
a("gemini-2.5-pro", { messages: [
  { role: "system", content: "be nice" },
  { role: "system", content: [{ type: "text", text: "l1" }, { type: "text", text: "l2" }] },
  { role: "developer", content: "dev" },
  { role: "user", content: "u1" },
  { role: "user", content: "u2" },
  { role: "assistant", content: "a1" },
] }, true, null, EO("gemini-2.5-pro"));
a("gemini-2.5-pro", { messages: [
  { role: "user", content: [
    { type: "text", text: "look" },
    { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } },
    { type: "image_url", image_url: { url: "https://x/y.png" } },
  ]},
] }, true, null, EO("gemini-2.5-pro"));

// ---- tool_calls → functionCall / functionResponse parts (postProcess!) ----
a("gemini-2.5-pro", { messages: [
  { role: "user", content: "weather?" },
  { role: "assistant", tool_calls: [
    { id: "call_1", type: "function", function: { name: "get_weather", arguments: "{\"city\":\"Hanoi\"}" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: "sunny" },
  { role: "user", content: "thanks" },
] }, true, null, EO("gemini-2.5-pro"));
a("gemini-2.5-pro", { messages: [
  { role: "assistant", reasoning_content: "thinking...", content: "answer" },
  { role: "user", content: "next" },
] }, true, null, EO("gemini-2.5-pro"));
a("gemini-2.5-pro", { messages: [
  { role: "assistant", content: [
    { type: "text", text: "working" },
    { type: "tool_use", id: "tu1", name: "direct_tool", input: { a: 1 } },
    { type: "tool_result", tool_use_id: "tu1", content: "res" },
  ]},
] }, true, null, EO("gemini-2.5-pro"));
// tools declaration → functionDeclarations
a("gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "f", description: "d", parameters: { type: "object" } } },
] }, true, null, EO("gemini-2.5-pro"));
// parallel tool calls
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "c1", type: "function", function: { name: "f1", arguments: "{}" } },
    { id: "c2", type: "function", function: { name: "f2", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "c1", content: "r1" },
  { role: "tool", tool_call_id: "c2", content: "r2" },
] }, true, null, EO("gemini-2.5-pro"));

// ---- generationConfig edges ----
for (const extra of [
  { temperature: 0.5, top_p: 0.9, max_tokens: 100 },
  { temperature: "hot", top_p: null, max_tokens: -1 },
  { max_completion_tokens: 50, presence_penalty: 0.1, frequency_penalty: -0.2, seed: 42 },
  { stop: ["\n\n", "END"], n: 2, logprobs: true },
])
  a("gemini-2.5-pro", { ...userMsg("hi"), ...extra }, true, null, EO("gemini-2.5-pro"));

// ---- response_format / modalities ----
a("gemini-2.5-pro", { ...userMsg("hi"), response_format: { type: "json_object" } }, true, null, EO("gemini-2.5-pro"));
a("gemini-2.5-pro", { ...userMsg("describe"), modalities: ["text", "image"] }, true, null, EO("gemini-2.5-pro"));

// ---- claude-model via gemini path (maxOutput forwarding) ----
a("claude-sonnet-4-5", userMsg("hi"), true, null, EO("claude-sonnet-4-5"));
a("claude-opus-4-5", { messages: [
  { role: "assistant", tool_calls: [{ id: "x", type: "function", function: { name: "f", arguments: "{}" } }] },
  { role: "tool", tool_call_id: "x", content: "r" },
] }, true, null, EO("claude-opus-4-5"));

// ---- run ----
for (const [fn, ...args] of cases) {
  let r, o, rErr, oErr;
  try { r = rust[fn](...args); } catch (e) { rErr = e; }
  try { o = oracle[fn](...args); } catch (e) { oErr = e; }
  try {
    assert.deepStrictEqual(
      rErr ? String(rErr.message || rErr) : norm(r),
      oErr ? String(oErr.message || oErr) : norm(o),
    );
    pass++;
  } catch (e) {
    fail++;
    console.log("FAIL", fn, JSON.stringify(args).slice(0, 300));
    console.log("  rust :", JSON.stringify(rErr ? String(rErr.message || rErr) : r)?.slice(0, 400));
    console.log("  oracl:", JSON.stringify(oErr ? String(oErr.message || oErr) : o)?.slice(0, 400));
  }
}
console.log(`${pass}/${cases.length} parity`);
process.exit(fail ? 1 : 0);
