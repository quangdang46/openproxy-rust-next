// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// args: [model, body, stream, credentials, entropy]
//   credentials = {rawHeaders?, connectionId?, providerSpecificData?}
//   entropy     = {now (ms epoch), uuid}
// NOTE: scope "kiro" derives conversationId from client session hints
// (x-session-id header / body.session_id / ...); without one it is a random
// UUID — nondeterministic across processes, so every case carries a session
// hint (unique per case unless deliberately reused for replay coverage).
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const NOW = 1767225600000; // 2026-01-01T00:00:00.000Z
const E = { now: NOW, uuid: "123e4567-e89b-42d3-a456-426614174000" };
let sidN = 0;
const sid = () => `sess-m-${sidN++}`;
const C = (over = {}, id = sid()) => ({
  rawHeaders: { "x-session-id": id },
  connectionId: `conn-${id}`,
  ...over,
});
// deterministic session via body.session_id (no headers at all)
const bodySid = (extra = {}) => ({ session_id: sid(), ...extra });
const PSD = (authMethod, profileArn, id = sid()) => ({
  rawHeaders: { "x-session-id": id },
  connectionId: `conn-${id}`,
  providerSpecificData: { authMethod, ...(profileArn !== undefined ? { profileArn } : {}) },
});

// The binary wire cannot carry JS Maps/Sets/_dates: the Rust port emits the
// index.cjs marker objects ({"$map": [[k,v]], ...}) literally, while the
// oracle returns real Maps. Normalize both sides to the revived form before
// comparing (same markers index.cjs decode() understands).
const single = (v, key) => v !== null && typeof v === "object" && !Array.isArray(v)
  && Object.keys(v).length === 1 && key in v;
const fromUnits = (units) => {
  let out = "";
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192));
  return out;
};
// Only plain objects/arrays carry markers; leave real Maps/Sets/Dates/etc. as-is.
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
const a = (...args) => cases.push(["openaiToKiroRequest", ...args]);

// ---- body/model/stream edge cases ----
for (const body of [null, undefined, 5, "s", true, [], {}, { messages: null }, { messages: 0 }, { messages: "ab" }, { messages: {} }, { messages: [5, true, "x", {}] }, { messages: [null] }])
  a("m", body, true, C(), E);
for (const model of [null, undefined, 5, "", "m", "claude-sonnet-4-5", "claude-opus-4-8-agentic", "gpt-5.6-sol-thinking", "auto", "deepseek-v3", "kimi-k2"])
  a(model, bodySid({ messages: [{ role: "user", content: "hi" }] }), true, C(), E);
for (const stream of [true, false, 0, "x", null, undefined, {}])
  a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), stream, C(), E);

// ---- entropy edge cases ----
a("m", bodySid({ messages: [] }), true, C(), { now: NOW });
a("m", bodySid({ messages: [] }), true, C(), { uuid: "u" });
a("m", bodySid({ messages: [] }), true, C(), {});
a("m", bodySid({ messages: [] }), true, C(), null);
a("m", bodySid({ messages: [] }), true, C(), "x");
a("m", bodySid({ messages: [] }), true, C(), { now: "not-a-date", uuid: "u" });
a("m", bodySid({ messages: [] }), true, C(), { now: 8.64e15 + 1, uuid: "u" });
a("m", bodySid({ messages: [] }), true, C(), { now: -8.64e15 - 1, uuid: "u" });
a("m", bodySid({ messages: [], tools: [{ type: "function", function: { name: "f" } }] }), true, C(), { now: NOW, uuid: "only-uuid" });

// ---- credentials / profileArn ----
// credentials without any session hint are nondeterministic (random
// conversationId) — cover them via body.session_id instead.
for (const cred of [null, undefined, 5, "s", [], {}])
  a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, cred, E);
for (const cred of [
  C({ connectionId: undefined }),
  C({ rawHeaders: { "session-id": "sess-alt" } }),
  C({ rawHeaders: { "x-claude-code-session-id": "cc-1" } }),
])
  a("m", { messages: [{ role: "user", content: "hi" }] }, true, cred, E);
// rawHeaders without a session key -> random conversationId; cover via body.session_id
for (const cred of [
  C({ rawHeaders: null }),
  C({ rawHeaders: { "Anthropic-Beta": "interleaved-thinking-2025-05-14" } }),
  C({ rawHeaders: { "anthropic-beta": "other" } }),
])
  a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, cred, E);
for (const psd of [
  { authMethod: "api_key" },
  { authMethod: "api_key", profileArn: "arn:custom" },
  { authMethod: "idc" },
  { authMethod: "external_idp" },
  { authMethod: "google" },
  { authMethod: "github" },
  { authMethod: "oauth" },
  { authMethod: "google", profileArn: "arn:social" },
  {},
])
  a("m", { messages: [{ role: "user", content: "hi" }] }, true, PSD(psd.authMethod, psd.profileArn), E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, { connectionId: "c", providerSpecificData: null }, E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, { connectionId: "c", providerSpecificData: "x" }, E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, { rawHeaders: {}, connectionId: "c", providerSpecificData: { authMethod: "api_key" } }, E);

// ---- system + roles + merging ----
a("m", bodySid({ messages: [
  { role: "system", content: "be nice" },
  { role: "system", content: [{ type: "text", text: "l1" }, { type: "text", text: "l2" }, { type: "image_url" }] },
  { role: "developer", content: "dev" },
  { role: "user", content: "u1" },
  { role: "user", content: "u2" },
  { role: "assistant", content: "a1" },
  { role: "assistant", content: "a2" },
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "user", content: [
    { type: "text", text: "look" },
    { type: "tool_result", tool_use_id: "tu1", content: "tr" },
    { type: "tool_result", tool_use_id: "tu2", content: [{ text: "x" }, { text: "y" }], is_error: true },
    { type: "text", text: "more" },
  ]},
  { role: "assistant", content: [{ type: "tool_use", id: "tu1", name: "f", input: { a: 1 } }] },
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "tool", tool_call_id: "t1", content: "result1", is_error: true },
  { role: "tool", tool_call_id: "t2", content: "result2", status: "error" },
  { role: "tool", tool_call_id: "t3", content: [
    { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } },
    { type: "image_url", image_url: { url: "https://x/img.png" } },
    { type: "image", source: { type: "base64", media_type: "image/jpeg", data: "REVG" } },
    { type: "image", source: { type: "url", url: "https://y" } },
    { type: "image_url", image_url: { url: "ftp://nope" } },
    { type: "image_url", image_url: {} },
    { type: "text", text: "cap" },
  ]},
  { role: "user", content: "after" },
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "tool", tool_call_id: "t9", content: [
    { type: "image_url", image_url: { url: "data:application/pdf;base64,JVBERi0=" } },
    { type: "text", text: "" },
    { type: "unknown", x: 1 },
  ]},
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "assistant", content: [
    { type: "text", text: "answer" },
    { type: "tool_use", id: "tu-x", name: "rawtool", input: { k: "v" } },
  ], tool_calls: [
    { type: "function", id: "call_1", function: { name: "get_weather", arguments: "{\"city\":\"SF\"}" } },
    { type: "function", function: { name: "no_id", arguments: "not-json" } },
    { type: "function", id: "call_3", function: { name: "bad_args", arguments: "{oops" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: "sunny" },
  { role: "tool", tool_call_id: "call_3", content: "cloudy" },
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "assistant", content: "only assistant" },
] }), true, C(), E);
a("m", bodySid({ messages: [
  { role: "assistant", content: "" },
  { role: "assistant", content: [{ type: "tool_use", name: "n", input: {} }] },
] }), true, C(), { now: NOW, uuid: "uuid-seed" });
a("m", bodySid({ messages: [
  { role: "user", content: [
    { type: "image_url", image_url: { url: "data:image/png;base64," + "A".repeat(100) } },
    { type: "image", source: { type: "base64", data: "QUJD" } }, // no media_type -> default
    { type: "text" }, // no text -> ""
    { type: "text", text: 5 }, // truthy non-string text
    "junk-part",
  ]},
] }), true, C(), E);

// ---- inference config ----
a("m", bodySid({ messages: [], temperature: 0.7, top_p: 0.9 }), true, C(), E);
a("m", bodySid({ messages: [], temperature: null, top_p: undefined }), true, C(), E);
a("m", bodySid({ messages: [], temperature: 0, top_p: 1 }), true, C(), E);
a("m", bodySid({ messages: [], temperature: "hot", top_p: {} }), true, C(), E);

// ---- thinking / effort / agentic ----
a("claude-sonnet-4-5", bodySid({ messages: [], reasoning_effort: "high" }), true, C(), E);
a("claude-sonnet-4-5", bodySid({ messages: [], reasoning_effort: "xhigh" }), true, C(), E);
a("claude-opus-4-6", bodySid({ messages: [], reasoning_effort: "max" }), true, C(), E);
a("gpt-5.6-sol", bodySid({ messages: [], reasoning_effort: "max" }), true, C(), E);
a("gpt-5.6-sol", bodySid({ messages: [], output_config: { effort: "low" } }), true, C(), E);
a("m-thinking", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, C(), E);
a("m-agentic", bodySid({ messages: [{ role: "user", content: "hi" }] }), true, C(), E);
a("m", bodySid({ messages: [{ role: "system", content: "<thinking_mode>enabled</thinking_mode>\n<max_thinking_length>100</max_thinking_length>" }] }), true, C(), E);
a("m", bodySid({ system: "<thinking_mode>interleaved</thinking_mode>" }), true, C(), E);
a("m", bodySid({ messages: [{ role: "user", content: [{ type: "text", text: "<thinking_mode>enabled</thinking_mode>" }] }] }), true, C(), E);
a("claude-sonnet-4-5", bodySid({ messages: [], thinking: { type: "enabled", budget_tokens: 5000 } }), true, C(), E);
a("m", bodySid({ messages: [], output_config: { effort: "bogus" }, reasoning: { effort: "medium" } }), true, C(), E);

// ---- tools ----
a("m", bodySid({ messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "echo", description: "echoes", parameters: { type: "object" } } },
  { function: { name: "legacy", description: "no type" } },
  { type: "function" },
  { type: "function", function: {} },
  null, "junk", 42,
] }), true, C(), E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "mcp__a__b__c", parameters: { type: "object" } } },
  { type: "function", function: { name: "dup" } },
  { type: "function", function: { name: "dup" } },
] }), true, C(), E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }], tools: "not-array" }), true, C(), E);
a("m", bodySid({ messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "weird name!", description: 0, parameters: "notobj" } },
] }), true, C(), E);

// ---- session identity / replay across calls (deliberately shared id) ----
const REPLAY_SID = "sess-replay-shared";
a("m", { session_id: REPLAY_SID, messages: [{ role: "user", content: "first" }] }, true, C({}, REPLAY_SID), E);
a("m", { session_id: REPLAY_SID, messages: [{ role: "user", content: "first" }, { role: "assistant", content: "ans" }, { role: "user", content: "second" }] }, true, C({}, REPLAY_SID), E);
a("m", { session_id: REPLAY_SID, messages: [{ role: "user", content: "third" }] }, true, C({ rawHeaders: { "x-session-id": "sess-other" } }, "sess-other"), E);

for (const [fn, ...args] of cases) {
  let r, o, rErr, oErr;
  try { r = rust[fn](...args); } catch (e) { rErr = e; }
  try { o = oracle[fn](...args); } catch (e) { oErr = e; }
  try {
    assert.deepStrictEqual(rErr ? String(rErr.message || rErr) : norm(r), oErr ? String(oErr.message || oErr) : norm(o));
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
