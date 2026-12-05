// Semantic inputs for openai-to-gemini.js record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now, uuids[], rands[], thoughtSigs{}, maxOutput }
//   - uuids consumed in call order (projectId/requestId/sessionId generators)
//   - rands consumed by generateProjectId's two Math.random() picks
//   - maxOutput MUST equal getCapabilitiesForModel(null, model).maxOutput for
//     claude-model antigravity cases (the Rust port forwards it to
//     openai-to-claude-request; the oracle resolves it live — a mismatch
//     shows up as a diff failure on max_tokens clamping).
//   - credentials._clientSessionId is ALWAYS a non-empty string on envelope
//     paths so toNumericSessionId succeeds and the random deriveSessionId
//     fallback is never reached.
//   - Seeded thoughtSig ids are globally unique ("gsig-*") — the oracle's
//     memory store persists across cases in one process.

import { getCapabilitiesForModel } from "../../js/9router/open-sse/providers/capabilities.js";

const NOW = 1767225600000;
const UUIDS = [
  "11111111-2222-4333-8444-555555555555",
  "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
  "01234567-89ab-4cde-8f01-23456789abcd",
  "fedcba98-7654-4210-8fed-cba987654321",
  "99999999-8888-4777-8666-555544443333",
  "12345678-1234-4234-8234-123456789012",
  "abcdef01-2345-4678-89ab-cdef01234567",
  "0f1e2d3c-4b5a-4978-8a9b-0c1d2e3f4a5b",
];
const RANDS = [0.1, 0.9, 0.5, 0.3, 0.7, 0.2, 0.8, 0.4];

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

const cases = [];
const add = (fn, model, body, stream, credentials, entropy) =>
  cases.push({ fn, args: [model, body, stream, credentials, entropy] });
const G = "openaiToGeminiRequest";
const C = "openaiToGeminiCLIRequest";
const AG = "openaiToAntigravityRequest";

const SESS = { _clientSessionId: "12345" };
const SESS2 = { _clientSessionId: "sess-abc-999" };
const SESSNUM = { _clientSessionId: "-987654321" };

// ══════════════ A: openaiToGeminiRequest ══════════════

// body / model edges
add(G, "gemini-2.5-pro", null, true, null, E());
add(G, "gemini-2.5-pro", undefined, true, null, E());
add(G, "gemini-2.5-pro", 5, true, null, E());
add(G, "gemini-2.5-pro", "str", true, null, E());
add(G, "gemini-2.5-pro", {}, true, null, E());
add(G, "gemini-2.5-pro", { messages: null }, true, null, E());
add(G, "gemini-2.5-pro", { messages: "abc" }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [null, 5, "x"] }, true, null, E());
add(G, null, { messages: [{ role: "user", content: "hi" }] }, true, null, E());
add(G, 123, { messages: [{ role: "user", content: "hi" }] }, true, null, E());
add(G, {}, { messages: [{ role: "user", content: "hi" }] }, true, null, E());

// sampling params: gemini-4 strips temperature/topP/topK; others keep
for (const m of ["gemini-4", "gemini-4.1-pro", "google/gemini-4-flash", "Gemini-4-Pro", "gemini-4o", "vertex/gemini-4.5"]) {
  add(G, m, { messages: [{ role: "user", content: "hi" }], temperature: 0.5, top_p: 0.9, top_k: 40, max_tokens: 100 }, true, null, E());
}
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }], temperature: 0.5, top_p: 0.9, top_k: 40, max_tokens: 100, max_completion_tokens: 55 }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }], temperature: undefined, top_p: null, top_k: 0, max_tokens: 0 }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }], temperature: "hot", top_p: {}, top_k: [], max_tokens: "many" }, true, null, E());

// system messages
add(G, "gemini-2.5-pro", { messages: [{ role: "system", content: "only sys" }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "system", content: [{ type: "text", text: "a" }, { type: "text", text: "b" }] }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "system", content: "sys one" },
  { role: "system", content: "sys two wins" },
  { role: "user", content: "hi" },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "system", content: 42 },
  { role: "user", content: "hi" },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "system", content: [{ type: "image_url", image_url: { url: "data:image/png;base64,AA==" } }, { type: "text", text: "sys text" }] },
  { role: "user", content: "hi" },
] }, true, null, E());

// user content shapes
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: [
  { type: "text", text: "hello" },
  { type: "image_url", image_url: { url: "data:image/png;base64,iVBOR==" } },
  { type: "image_url", image_url: { url: "data:image/jpeg;base64,/9j/4A==" } },
  { type: "image_url", image_url: { url: "https://example.com/pic.PNG?x=1" } },
  { type: "image_url", image_url: { url: "https://example.com/pic.jpeg" } },
  { type: "image_url", image_url: { url: "https://example.com/pic.webp" } },
  { type: "image_url", image_url: { url: "https://example.com/noext" } },
  { type: "image_url", image_url: { url: "ftp://example.com/x.png" } },
  { type: "image_url", image_url: { url: "data:image/png;base64" } },       // no comma -> skip
  { type: "image_url", image_url: { url: "data:text/plain;base64,QUJD" } },
  { type: "input_audio", input_audio: { data: "QUJD", format: "mp3" } },
  { type: "input_audio", input_audio: { data: "QUJD" } },
  { type: "audio_url", audio_url: { url: "data:audio/wav;base64,QUJD" } },
  { type: "file", file: { file_data: "data:application/pdf;base64,JVBER" } },
  { type: "file", file: { file_data: "https://x/f.pdf" } },
  { type: "mystery", text: "ignored" },
  "raw-string",
  null,
] }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: [] }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: null }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: 0 }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "developer", content: "dev msg" }] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "tool", content: "orphan tool" }] }, true, null, E());

// assistant: text / reasoning / tool_calls
add(G, "gemini-2.5-pro", { messages: [
  { role: "user", content: "q" },
  { role: "assistant", content: "answer" },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", reasoning_content: "thinking hard", content: "answer" },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", reasoning_content: "", content: [{ type: "text", text: "arr content" }] },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", content: null, tool_calls: [
    { id: "call_1", type: "function", function: { name: "get_weather", arguments: '{"city":"HCM"}' } },
    { id: "call_2", type: "function", function: { name: "get_time", arguments: "not json" } },
    { id: "call_3", type: "function", function: { name: "no_args" } },
    { id: "call_4", type: "function", function: { name: "null_args", arguments: null } },
    { id: "call_5", type: "other", function: { name: "skipped" } },
    { type: "function", function: { name: "no_id" } },
    { id: "", type: "function", function: { name: "empty_id" } },
    { id: 42, type: "function", function: { name: "num_id" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: '{"temp":30}' },
  { role: "tool", tool_call_id: "call_2", content: "plain result" },
  { role: "tool", tool_call_id: "call_3", content: 42 },
  { role: "tool", tool_call_id: "call_4", content: null },
  { role: "tool", tool_call_id: "call_missing", content: "orphan" },
] }, true, null, E());

// duplicate tool_call ids (#4532 uniquifier + #4273 response queues)
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "dup", type: "function", function: { name: "toolA", arguments: "{}" } },
    { id: "dup", type: "function", function: { name: "toolB", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "dup", content: "first result" },
  { role: "tool", tool_call_id: "dup", content: "second result" },
  { role: "assistant", tool_calls: [
    { id: "dup", type: "function", function: { name: "toolC", arguments: "{}" } },
    { id: "dup-2", type: "function", function: { name: "toolD", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "dup", content: "third result" },
  { role: "tool", tool_call_id: "dup-2", content: "fourth" },
] }, true, null, E());
// duplicate id where emitted "-2" suffix collides with a real id
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "x", type: "function", function: { name: "a", arguments: "{}" } },
    { id: "x", type: "function", function: { name: "b", arguments: "{}" } },
    { id: "x-2", type: "function", function: { name: "c", arguments: "{}" } },
    { id: "x", type: "function", function: { name: "d", arguments: "{}" } },
  ]},
] }, true, null, E());
// tool_calls but no responses, last message -> no functionResponse turn
add(G, "gemini-2.5-pro", { messages: [
  { role: "user", content: "q" },
  { role: "assistant", tool_calls: [
    { id: "lonely", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
] }, true, null, E());
// intermediate assistant with tool_calls but empty queue -> "" responses when isIntermediate
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "mid", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
  { role: "user", content: "next" },
] }, true, null, E());
// tool message before any call; tool_call_id falsy
add(G, "gemini-2.5-pro", { messages: [
  { role: "tool", tool_call_id: "", content: "x" },
  { role: "tool", content: "no id" },
  { role: "user", content: "hi" },
] }, true, null, E());
// tool result content parses as JSON scalar/array/null
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "j1", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "j2", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "j3", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "j4", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "j1", content: "[1,2,3]" },
  { role: "tool", tool_call_id: "j2", content: "\"str\"" },
  { role: "tool", tool_call_id: "j3", content: "null" },
  { role: "tool", tool_call_id: "j4", content: "true" },
] }, true, null, E());
// name fallback: callName missing -> tcID2Name -> id-split heuristic
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "call_abc-def-ghi", type: "function", function: { name: "", arguments: "{}" } },
    { id: "short", type: "function", function: { arguments: "{}" } },
    { id: "n", type: "function" },
  ]},
] }, true, null, E());
// function name sanitization
add(G, "gemini-2.5-pro", { messages: [], tools: [
  { type: "function", function: { name: "9lives.tool:ok-name", description: "d", parameters: { type: "object" } } },
  { type: "function", function: { name: "!!!", parameters: {} } },
  { type: "function", function: { name: "x".repeat(100), parameters: {} } },
  { type: "function", function: { name: "", parameters: {} } },
  { type: "function", function: { parameters: {} } },
] }, true, null, E());

// tools: openai + claude-ish + dirty schemas
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "fn1", description: "d", parameters: { type: "object", properties: { a: { type: "string" } }, required: ["a", "ghost"] } } },
  { name: "claude_style", description: "cd", input_schema: { type: "object", properties: {} } },
  { name: "claude2", input_schema: { const: 5, enum: [1, "x", null] } },
  { type: "function" },
  { type: "function", function: null },
  "bare",
  null,
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [], tools: [
  { type: "function", function: { name: "dirty", parameters: {
    type: "object",
    properties: {
      p1: { anyOf: [{ type: "object", properties: { x: { type: "number" } } }, { type: "null" }] },
      p2: { oneOf: [{ type: "array", items: { type: "string" } }, { type: "null" }] },
      p3: { allOf: [{ properties: { y: { type: "boolean" } }, required: ["y"] }] },
      p4: { type: ["string", "null"] },
      p5: { type: ["object", "array", "null"], properties: { z: {} } },
      p6: { prefixItems: [{ type: "string" }], type: "array" },
      p7: { type: "array" },
      p8: {},
      p9: { type: "object", properties: {}, required: ["nope"] },
      p10: { $ref: "#/$defs/x", "x-custom": 1, minLength: 3, format: "email" },
      p11: { type: "object", properties: { nested: { deprecated: true, readOnly: 1, default: "d", examples: [1] } } },
    },
    required: ["p1", "missing"],
    additionalProperties: false,
    minProperties: 1,
  } } },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [], tools: [
  { name: "t1", input_schema: null },
  { name: "t2", input_schema: "str" },
  { name: "t3", input_schema: 42 },
  { name: "t4" },
] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [], tools: [] }, true, null, E());
add(G, "gemini-2.5-pro", { messages: [], tools: "nope" }, true, null, E());

// thoughtSig cache hits — unique seeded ids, gemini export (sessionId = _clientSessionId)
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-1", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "gsig-2", type: "function", function: { name: "u", arguments: "{}" } },
    { id: "gsig-1", type: "function", function: { name: "t2", arguments: "{}" } },  // dup: orig-id lookup
  ]},
] }, true, SESS, E({ thoughtSigs: { "gsig-1": "SIG_ONE", "gsig-2": "SIG_TWO" } }));
// seeded sig + reasoning_content on same message
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", reasoning_content: "hmm", tool_calls: [
    { id: "gsig-3", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
] }, true, null, E({ thoughtSigs: { "gsig-3": "SIG_THREE" } }));
// sig lookup with non-string id -> never hits (store requires string)
add(G, "gemini-2.5-pro", { messages: [
  { role: "assistant", tool_calls: [
    { id: 7, type: "function", function: { name: "t", arguments: "{}" } },
  ]},
] }, true, SESS, E({ thoughtSigs: { "7": "SHOULD_NOT_HIT" } }));

// stream/credentials variety on a normal case
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }] }, false, null, E());
add(G, "gemini-2.5-pro", { messages: [{ role: "user", content: "hi" }] }, "yes", { _clientSessionId: "s", projectId: "p", email: "e@x", connectionId: "c" }, E());

// ══════════════ B: openaiToGeminiCLIRequest (envelope) ══════════════

const cliBody = { messages: [
  { role: "system", content: "sys" },
  { role: "user", content: "hi" },
  { role: "assistant", reasoning_content: "thought", tool_calls: [
    { id: "cli-call-1", type: "function", function: { name: "do_it", arguments: '{"x":1}' } },
  ]},
  { role: "tool", tool_call_id: "cli-call-1", content: "done" },
], tools: [
  { type: "function", function: { name: "do_it", description: "d", parameters: { type: "object", properties: { x: { type: "integer", minimum: 0 } } } } },
] };

// no credentials -> generated project/request/session ids
add(C, "gemini-2.5-cli", cliBody, true, null, E());
add(C, "gemini-2.5-cli", cliBody, true, {}, E());
add(C, "gemini-2.5-cli", { messages: [{ role: "user", content: "hi" }] }, true, null, E());  // no tools -> no toolConfig
// deterministic session via _clientSessionId
add(C, "gemini-2.5-cli", cliBody, true, SESS, E());
add(C, "gemini-2.5-cli", cliBody, true, SESSNUM, E());
add(C, "gemini-2.5-cli", cliBody, true, SESS2, E());   // non-numeric -> sha256 "-<int64>"
// projectId provided -> no generateProjectId entropy
add(C, "gemini-2.5-cli", cliBody, true, { projectId: "my-proj", _clientSessionId: "777" }, E());
add(C, "gemini-2.5-cli", cliBody, true, { projectId: "", _clientSessionId: "777" }, E());  // falsy -> generate
add(C, "gemini-2.5-cli", cliBody, true, { projectId: 0, _clientSessionId: "777" }, E());
add(C, "gemini-2.5-cli", cliBody, true, { projectId: { nested: 1 }, _clientSessionId: "777" }, E());
// _clientSessionId variants -> generateSessionId fallback (uuid + now)
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: "" }, E());
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: 123 }, E());
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: null }, E());
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: "   " }, E());   // trims to empty -> generate
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: " padded " }, E()); // trims -> "padded" -> hashed
add(C, "gemini-2.5-cli", cliBody, true, { _clientSessionId: "x".repeat(300) }, E()); // >256 utf16 -> generate
// credentials non-object
add(C, "gemini-2.5-cli", cliBody, true, "str-cred", E());
add(C, "gemini-2.5-cli", cliBody, true, 42, E());
add(C, "gemini-2.5-cli", cliBody, true, [1, 2], E());
// gemini-4 model strips sampling in inner base
add(C, "gemini-4", { ...cliBody, temperature: 0.2, top_p: 0.5, max_tokens: 10 }, true, SESS, E());
// thoughtSig on CLI path uses sessionId=null (inner call has no credentials)
add(C, "gemini-2.5-cli", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-cli-1", type: "function", function: { name: "t", arguments: "{}" } },
  ]},
] }, true, SESS, E({ thoughtSigs: { "gsig-cli-1": "CLI_SIG" } }));
// dirty schema cleaned twice (base + CLI pass)
add(C, "gemini-2.5-cli", { messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "twice", parameters: { anyOf: [{ type: "object", properties: { a: {} } }], "x-foo": 1 } } },
] }, true, SESS, E());
// body edges
add(C, "gemini-2.5-cli", null, true, SESS, E());
add(C, "gemini-2.5-cli", {}, true, null, E());

// ══════════════ C: openaiToAntigravityRequest ══════════════

const agBody = { messages: [
  { role: "system", content: "you are helpful" },
  { role: "user", content: "hi" },
  { role: "assistant", content: "let me check", tool_calls: [
    { id: "ag-call-1", type: "function", function: { name: "lookup", arguments: '{"q":"x"}' } },
  ]},
  { role: "tool", tool_call_id: "ag-call-1", content: "result-data" },
], tools: [
  { type: "function", function: { name: "lookup", description: "d", parameters: { type: "object", properties: { q: { type: "string" } } } } },
], temperature: 0.3, max_tokens: 2048 };

// non-claude model -> geminiCLI + antigravity envelope
add(AG, "gemini-3-pro", agBody, true, SESS, EO("gemini-3-pro"));
// NOTE: credentials=null would reach deriveSessionId() -> real randomUUID +
// Date.now() (session-manager .node) — inherently nondeterministic, can never
// diff-match. AG cases must always carry a toNumericSessionId-accepted
// _clientSessionId; projectId stays absent so generateProjectId still runs.
add(AG, "gemini-3-pro", agBody, true, { _clientSessionId: "ag-noproj-1" }, EO("gemini-3-pro")); // generate project/request ids
add(AG, "gemini-3-pro", { messages: [{ role: "user", content: "hi" }] }, true, { projectId: "p", _clientSessionId: "42" }, EO("gemini-3-pro"));
add(AG, "gemini-4", { ...agBody, temperature: 0.9, top_k: 5 }, true, SESS, EO("gemini-4"));
// claude models -> claude path
for (const m of ["claude-sonnet-4-5", "claude-opus-4-1", "CLAUDE-3-5-sonnet", "anthropic/claude-x"]) {
  add(AG, m, agBody, true, SESS, EO(m));
}
add(AG, "claude-sonnet-4-5", { messages: [{ role: "user", content: "hi" }] }, true, { _clientSessionId: "ag-noproj-2" }, EO("claude-sonnet-4-5")); // generate project/request ids
add(AG, "claude-sonnet-4-5", { messages: [
  { role: "system", content: "sys prompt" },
  { role: "user", content: [{ type: "text", text: "look at this" }, { type: "image_url", image_url: { url: "data:image/png;base64,AA==" } }] },
  { role: "assistant", reasoning_content: "hmm", content: "checking", tool_calls: [
    { id: "ag-dup", type: "function", function: { name: "t1", arguments: "{}" } },
    { id: "ag-dup", type: "function", function: { name: "t2", arguments: "{\"b\":2}" } },
  ]},
  { role: "tool", tool_call_id: "ag-dup", content: "r1" },
  { role: "tool", tool_call_id: "ag-dup", content: "r2" },
], tools: [
  { type: "function", function: { name: "t1", parameters: { type: "object" } } },
] }, true, SESS2, EO("claude-sonnet-4-5"));
// claude path: no tools, string system via claudeRequest.system? (openai path builds system array)
add(AG, "claude-opus-4-1", { messages: [{ role: "user", content: "hi" }], max_tokens: 99999 }, true, SESS, EO("claude-opus-4-1"));  // maxOutputTokens clamp via maxOutput
add(AG, "claude-opus-4-1", { messages: [{ role: "user", content: "hi" }], temperature: 2.5 }, true, { projectId: "pp", _clientSessionId: "5" }, EO("claude-opus-4-1"));
// antigravity thoughtSig: claude path uses _clientSessionId; block.id = tc.id
add(AG, "claude-sonnet-4-5", { messages: [
  { role: "assistant", tool_calls: [
    { id: "gsig-ag-1", type: "function", function: { name: "t", arguments: "{}" } },
    { id: "gsig-ag-2", type: "function", function: { name: "u", arguments: "{}" } },
  ]},
] }, true, SESS, EO("claude-sonnet-4-5", { thoughtSigs: { "gsig-ag-1": "AG_SIG1", "gsig-ag-2": "AG_SIG2" } }));
// tool_use id from assistant CONTENT parts (claude-shaped content in openai msg)
add(AG, "claude-sonnet-4-5", { messages: [
  { role: "assistant", content: [
    { type: "text", text: "working" },
    { type: "tool_use", id: "gsig-ag-3", name: "direct_tool", input: { a: 1 } },
    { type: "tool_result", tool_use_id: "gsig-ag-3", content: "res" },
  ]},
] }, true, SESS, EO("claude-sonnet-4-5", { thoughtSigs: { "gsig-ag-3": "AG_SIG3" } }));
// model that throws in isClaudeModel
add(AG, 123, { messages: [] }, true, SESS, EO(123));
add(AG, null, { messages: [] }, true, SESS, EO(null));
add(AG, {}, { messages: [] }, true, SESS, EO({}));
add(AG, ["claude"], { messages: [] }, true, SESS, EO(["claude"]));  // array .toLowerCase? arrays have no toLowerCase -> throw
// "claude" substring edge: contains but not a claude model name
add(AG, "notclaude-but-has-it", agBody, true, SESS, EO("notclaude-but-has-it"));
add(AG, "my-claude-wrapper", agBody, true, SESS, EO("my-claude-wrapper"));
// body edges on both paths
add(AG, "gemini-3-pro", null, true, SESS, EO("gemini-3-pro"));
add(AG, "claude-sonnet-4-5", null, true, SESS, EO("claude-sonnet-4-5"));
add(AG, "claude-sonnet-4-5", {}, true, SESS, EO("claude-sonnet-4-5"));
add(AG, "gemini-3-pro", { messages: "abc" }, true, SESS, EO("gemini-3-pro"));
// stream false
add(AG, "claude-sonnet-4-5", agBody, false, SESS, EO("claude-sonnet-4-5"));
add(AG, "gemini-3-pro", agBody, false, SESS, EO("gemini-3-pro"));

console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
