// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// args: [model, body, stream, credentials, entropy]
// NOTE: openaiToAntigravityRequest must NEVER get credentials lacking a
// toNumericSessionId-accepted _clientSessionId — that reaches the real
// session-manager deriveSessionId (randomUUID + Date.now), which is
// nondeterministic by design. CLI/G exports are safe with any credentials.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { getCapabilitiesForModel } from "../../js/9router/open-sse/providers/capabilities.js";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

// The Rust port forwards entropy.maxOutput as env.maxOutput to the claude
// path; the oracle resolves getCapabilitiesForModel(null, model).maxOutput
// itself. Feed the REAL capability value so both sides agree.
const maxOutputFor = (m) => {
  try { return getCapabilitiesForModel(null, m)?.maxOutput; } catch { return undefined; }
};

const NOW = 1767225600000;
// Fresh fixture per call (consumption is index-based; arrays are not mutated).
const E = (over = {}) => ({
  now: NOW,
  uuids: [
    "11111111-2222-4333-8444-555555555555",
    "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
    "01234567-89ab-4cde-8f01-23456789abcd",
    "fedcba98-7654-4210-8fed-cba987654321",
    "99999999-8888-4777-8666-555544443333",
    "12345678-1234-4234-8234-123456789012",
    "abcdef01-2345-4678-89ab-cdef01234567",
    "0f1e2d3c-4b5a-4978-8a9b-0c1d2e3f4a5b",
  ],
  rands: [0.1, 0.9, 0.5, 0.3, 0.7, 0.2, 0.8, 0.4, 0.6, 0.25, 0.75, 0.05],
  thoughtSigs: {},
  ...over,
});
// EO(model): entropy with the real capabilities maxOutput (AG claude path).
const EO = (m, over = {}) => E({ maxOutput: maxOutputFor(m), ...over });

const G = "openaiToGeminiRequest";
const C = "openaiToGeminiCLIRequest";
const AG = "openaiToAntigravityRequest";

const CREDS = { projectId: "proj-x", _clientSessionId: "777", email: "e@x.io", connectionId: "conn-1" };
const CREDS_INT = { projectId: "p2", _clientSessionId: "12345" };
const CREDS_HASH = { _clientSessionId: "sess-abc-999" }; // -> "-<sha256>"
const AGC = (sid) => ({ projectId: "ag-proj", _clientSessionId: sid, email: "ag@x.io" });

let pass = 0, fail = 0;
const cases = [];
const a = (...args) => cases.push([G, ...args]);
const b = (...args) => cases.push([C, ...args]);
// AG wrapper: fills entropy.maxOutput with the real capabilities value when
// the caller didn't set one (the claude path consumes it; other paths ignore).
const g = (model, body, stream, creds, ent = E()) =>
  cases.push([AG, model, body, stream, creds, {
    ...ent,
    maxOutput: ent.maxOutput !== undefined ? ent.maxOutput : maxOutputFor(model),
  }]);

const HI = { messages: [{ role: "user", content: "hi" }] };

// ══ openaiToGeminiRequest ══
// body/model/stream edges
a("gemini-2.5-pro", null, true, null, E());
a("gemini-2.5-pro", undefined, true, CREDS, E());
a("gemini-2.5-pro", "str", true, CREDS, E());
a("gemini-2.5-pro", 5, true, CREDS, E());
a("gemini-2.5-pro", [], true, CREDS, E());
a("gemini-2.5-pro", {}, true, CREDS, E());
a("gemini-2.5-pro", { messages: null }, true, CREDS, E());
a("gemini-2.5-pro", { messages: "x" }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [null, 0, "s", {}, []] }, true, CREDS, E());
a(null, HI, true, CREDS, E());
a(42, HI, true, CREDS, E());
a("", HI, true, CREDS, E());
a("gemini-2.5-pro", HI, "yes", CREDS, E());
a("gemini-2.5-pro", HI, false, CREDS, E());
a("gemini-2.5-pro", HI, undefined, CREDS, E());

// system + roles + content shapes
a("gemini-2.5-pro", { messages: [
  { role: "system", content: "be nice" },
  { role: "system", content: [{ type: "text", text: "l1" }, { type: "text", text: "l2" }] },
  { role: "developer", content: "dev note" },
  { role: "user", content: "u1" },
  { role: "user", content: [{ type: "text", text: "part" }, { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } }] },
  { role: "assistant", content: "a1" },
  { role: "assistant", content: "a2" },
  { role: "tool", tool_call_id: "t1", content: "tool result" },
]}, true, CREDS, E());

// tool_calls: valid, dup ids, missing function (throws), weird names/types
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "call_1", type: "function", function: { name: "get_weather", arguments: "{\"city\":\"SF\"}" } },
    { id: "call_1", type: "function", function: { name: "second", arguments: "not json {" } },
    { id: "call_2", type: "function", function: { name: " spaced name!", arguments: 42 } },
    { id: "call_3", type: "other", function: { name: "skipped" } },
    { type: "function", function: { name: "no-id", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: "r1" },
  { role: "tool", tool_call_id: "call_1", content: "r2" },
]}, true, CREDS, E());
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "pm-1", type: "function" }, // no `function` -> tc.function.name throws
  ]},
]}, true, CREDS, E());
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "pm-2", type: "function", function: null },
  ]},
]}, true, CREDS, E());
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "pm-3", type: "function", function: "just-a-string" },
    { id: "pm-4", type: "function", function: 7 },
    { id: "pm-5", type: "function", function: ["x"] },
  ]},
]}, true, CREDS, E());
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: "not-iterable" },
]}, true, CREDS, E());
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [{ id: "x", type: "function", function: { name: "" , arguments: "{}" } }] },
]}, true, CREDS, E());

// tools + tool_choice + generation config
a("gemini-2.5-pro", { messages: [], tools: [
  { type: "function", function: { name: "echo", description: "echoes", parameters: { type: "object", properties: { q: { type: "string" } } } } },
  { type: "function", function: { name: "bad name!", parameters: null } },
  { type: "function" },
  { type: "function", function: {} },
  null, "junk", 42, [],
], tool_choice: "auto", temperature: 0.7, top_p: 0.9, max_tokens: 1024, top_k: 40,
  stop: ["END"], presence_penalty: 0.1, frequency_penalty: 0.2, seed: 7,
  reasoning_effort: "high", service_tier: "auto", n: 1, user: "u",
  parallel_tool_calls: false, metadata: { k: "v" },
}, true, CREDS, E());
for (const tc of ["auto", "required", "none", "bogus", { type: "function", function: { name: "forced" } }, { type: "any" }, 0, {}, null])
  a("gemini-2.5-pro", { messages: [], tool_choice: tc }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], tools: "not-array" }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], tools: null }, true, CREDS, E());

// response_format / thinking / schema cleaning
a("gemini-2.5-pro", { messages: [], response_format: { type: "json_object" } }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], response_format: { type: "json_schema", json_schema: { schema: { type: "object", properties: { a: { type: "string", enum: ["x"] }, b: { $ref: "#/x" } } } } } }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], thinking: { type: "enabled", budget_tokens: 5000 } }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], thinking: { type: "disabled" } }, true, CREDS, E());
a("gemini-2.5-pro", { messages: [], thinking: null }, true, CREDS, E());

// thought signatures: seeded hits on G path (sessionId = _clientSessionId)
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-g1", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "gsig-g2", type: "function", function: { name: "u", arguments: "{}" } },
    { id: "gsig-g3", type: "function", function: { name: "v", arguments: "{}" } },
  ]},
]}, true, CREDS, E({ thoughtSigs: { "gsig-g1": "SIG_G1", "777:gsig-g2": "SIG_G2_SESS", "gsig-g3": "" } }));
// sessionId null (no credentials) -> bare-key lookup only
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-g4", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
]}, true, null, E({ thoughtSigs: { "gsig-g4": "SIG_G4", "777:gsig-g4": "SIG_G4_SESS" } }));
// numeric-ish sessionId + int-string _clientSessionId
a("gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-g5", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
]}, true, CREDS_INT, E({ thoughtSigs: { "gsig-g5": "SIG_G5", "12345:gsig-g5": "SIG_G5_SESS" } }));

// images / media parts
a("gemini-2.5-pro", { messages: [
  { role: "user", content: [
    { type: "text", text: "look" },
    { type: "image_url", image_url: { url: "data:image/png;base64,iVBORw0KGgo=" } },
    { type: "image_url", image_url: { url: "https://x/img.png" } },
    { type: "image", source: { type: "base64", media_type: "image/jpeg", data: "QUJD" } },
    { type: "file", file: { file_data: "data:application/pdf;base64,JVBERi0=" } },
    { type: "input_audio", input_audio: { data: "QUJD", format: "mp3" } },
    { type: "weird", x: 1 },
    "bare-string-part",
    42,
    null,
  ]},
]}, true, CREDS, E());

// ══ openaiToGeminiCLIRequest (envelope, isAntigravity=false) ══
b("gemini-2.5-cli", HI, true, null, E());
b("gemini-2.5-cli", HI, true, CREDS, E());
b("gemini-2.5-cli", HI, true, CREDS_INT, E());
b("gemini-2.5-cli", HI, true, CREDS_HASH, E());
b("gemini-2.5-cli", HI, true, {}, E());
b("gemini-2.5-cli", HI, true, { projectId: "" }, E());
b("gemini-2.5-cli", HI, true, { projectId: 0, _clientSessionId: "1" }, E());
b("gemini-2.5-cli", HI, true, { projectId: { nested: 1 }, _clientSessionId: "1" }, E());
b("gemini-2.5-cli", HI, true, { _clientSessionId: "" }, E());       // -> generateSessionId
b("gemini-2.5-cli", HI, true, { _clientSessionId: 123 }, E());      // -> generateSessionId? (number)
b("gemini-2.5-cli", HI, true, { _clientSessionId: null }, E());
b("gemini-2.5-cli", HI, true, { _clientSessionId: "   " }, E());
b("gemini-2.5-cli", HI, true, { _clientSessionId: " padded " }, E());
b("gemini-2.5-cli", HI, true, { _clientSessionId: "x".repeat(300) }, E());
b("gemini-2.5-cli", HI, true, "creds-string", E());
b("gemini-2.5-cli", HI, true, 42, E());
b("gemini-2.5-cli", null, true, CREDS, E());
b("gemini-2.5-cli", { messages: [{ role: "user", content: "hi" }] }, false, CREDS, E());
// CLI: tools + toolConfig on envelope; inner thoughtSig sessionId=null
b("gemini-2.5-cli", { messages: [
  { role: "assistant", tool_calls: [
    { id: "cli-sig-1", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
], tools: [
  { type: "function", function: { name: "t", parameters: { type: "object" } } },
]}, true, CREDS, E({ thoughtSigs: { "cli-sig-1": "CLI_SIG" } }));
b("gemini-2.5-cli", { messages: [
  { role: "system", content: "sys" },
  { role: "user", content: [{ type: "text", text: "hi" }, { type: "image_url", image_url: { url: "data:image/png;base64,AA==" } }] },
  { role: "assistant", content: "ans", tool_calls: [
    { id: "cli-dup", type: "function", function: { name: "t1", arguments: "{}" } },
    { id: "cli-dup", type: "function", function: { name: "t2", arguments: "{\"b\":2}" } },
  ]},
  { role: "tool", tool_call_id: "cli-dup", content: "r1" },
  { role: "tool", tool_call_id: "cli-dup", content: "r2" },
]}, true, CREDS, E());

// ══ openaiToAntigravityRequest ══
const AG_BODY = { messages: [
  { role: "system", content: "you are helpful" },
  { role: "user", content: "hi" },
  { role: "assistant", content: "let me check", tool_calls: [
    { id: "ag-call-1", type: "function", function: { name: "lookup", arguments: "{\"q\":\"x\"}" } },
  ]},
  { role: "tool", tool_call_id: "ag-call-1", content: "result-data" },
], tools: [
  { type: "function", function: { name: "lookup", description: "d", parameters: { type: "object", properties: { q: { type: "string" } } } } },
], temperature: 0.3, max_tokens: 2048 };

// non-claude -> gemini path + antigravity envelope
g("gemini-3-pro", AG_BODY, true, AGC("777"), E({ maxOutput: 65535 }));
g("gemini-3-pro", HI, true, AGC("ag-noproj"), E());               // generated projectId
g("gemini-3-pro", AG_BODY, true, AGC("sess-abc-999"), E());        // hashed sessionId
// (AGC("") intentionally omitted: empty _clientSessionId reaches the real
//  deriveSessionId -> randomUUID+Date.now, nondeterministic by design.)
g("gemini-4", { ...AG_BODY, temperature: 0.9, top_k: 5 }, true, AGC("777"), E());
g("gemini-3-pro", null, true, AGC("777"), E());
g("gemini-3-pro", {}, true, AGC("777"), E());
g("gemini-3-pro", { messages: "abc" }, true, AGC("777"), E());
g("gemini-3-pro", AG_BODY, false, AGC("777"), E());
// credentials edge that still yields deterministic session (int-string)
g("gemini-3-pro", AG_BODY, true, { _clientSessionId: "42" }, E());
g("gemini-3-pro", AG_BODY, true, { _clientSessionId: "-123" }, E());

// claude models -> claude path + envelopeForClaude
for (const m of ["claude-sonnet-4-5", "claude-opus-4-1", "CLAUDE-3-5-sonnet", "anthropic/claude-x", "my-claude-wrapper", "notclaude-but-has-it"])
  g(m, AG_BODY, true, AGC("777"), E({ maxOutput: 64000 }));
g("claude-sonnet-4-5", HI, true, AGC("ag-noproj-2"), E());
g("claude-sonnet-4-5", AG_BODY, false, AGC("777"), E());
g("claude-opus-4-1", { messages: [{ role: "user", content: "hi" }], max_tokens: 99999, temperature: 2.5 }, true, { projectId: "pp", _clientSessionId: "5" }, E());
g("claude-sonnet-4-5", { messages: [
  { role: "system", content: "sys prompt" },
  { role: "user", content: [{ type: "text", text: "look" }, { type: "image_url", image_url: { url: "data:image/png;base64,AA==" } }] },
  { role: "assistant", reasoning_content: "hmm", content: "checking", tool_calls: [
    { id: "ag-dup", type: "function", function: { name: "t1", arguments: "{}" } },
    { id: "ag-dup", type: "function", function: { name: "t2", arguments: "{\"b\":2}" } },
  ]},
  { role: "tool", tool_call_id: "ag-dup", content: "r1" },
  { role: "tool", tool_call_id: "ag-dup", content: "r2" },
], tools: [
  { type: "function", function: { name: "t1", parameters: { type: "object" } } },
]}, true, AGC("sess-abc-999"), E());
// claude path thoughtSigs: _clientSessionId lookup
g("claude-sonnet-4-5", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-ag-1", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "gsig-ag-2", type: "function", function: { name: "u", arguments: "{}" } },
  ]},
]}, true, AGC("777"), E({ thoughtSigs: { "gsig-ag-1": "AG_SIG1", "777:gsig-ag-2": "AG_SIG2" } }));
// tool_use content parts on claude path
g("claude-sonnet-4-5", { messages: [
  { role: "assistant", content: [
    { type: "text", text: "working" },
    { type: "tool_use", id: "gsig-ag-3", name: "direct_tool", input: { a: 1 } },
    { type: "tool_result", tool_use_id: "gsig-ag-3", content: "res" },
  ]},
]}, true, AGC("777"), E({ thoughtSigs: { "gsig-ag-3": "AG_SIG3" } }));
// model edges -> isClaudeModel throws on null/number/object/array
g(123, { messages: [] }, true, AGC("777"), E());
g(null, { messages: [] }, true, AGC("777"), E());
g({}, { messages: [] }, true, AGC("777"), E());
g(["claude"], { messages: [] }, true, AGC("777"), E());
g("claude", null, true, AGC("777"), E());
g("claude", {}, true, AGC("777"), E());

// Canonicalize to wire form: JS addPlaceholders can leave own-props on
// arrays (invisible to JSON.stringify); strip them before comparing.
function canon(v) {
  if (Array.isArray(v)) return v.map(canon);
  if (v !== null && typeof v === "object") {
    const o = {};
    for (const [k, x] of Object.entries(v)) o[k] = canon(x);
    return o;
  }
  return v;
}

for (const [fn, ...args] of cases) {
  let r, o, rErr, oErr;
  try { r = rust[fn](...args); } catch (e) { rErr = e; }
  try { o = oracle[fn](...args); } catch (e) { oErr = e; }
  try {
    assert.deepStrictEqual(rErr ? String(rErr.message || rErr) : canon(r), oErr ? String(oErr.message || oErr) : canon(o));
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
