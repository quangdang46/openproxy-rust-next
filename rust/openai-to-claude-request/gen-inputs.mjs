// Semantic inputs for openai-to-claude.js record/diff.
// args: [model, body, stream, env] — env = {maxOutput} carries
// getCapabilitiesForModel(null, model).maxOutput (see oracle.mjs contract).
// Two exports: openaiToClaudeRequest (A) + openaiToClaudeRequestForAntigravity (B).

const E_DEF = { maxOutput: undefined };   // unknown model -> ceiling default
const E_HI  = { maxOutput: 128000 };       // e.g. Opus 4.8
const E_LO  = { maxOutput: 4096 };         // small ceiling -> clamps
const E_ZERO = { maxOutput: 0 };           // falsy -> || undefined
const E_NULL = { maxOutput: null };
const E_STR = { maxOutput: "64000" };      // non-number ceiling
const E_OBJ = { maxOutput: { nested: 1 } };
const E_NONE = {};                          // no maxOutput key
const E_ARR = [1, 2];                       // non-object env
const E_NUM = 5;

const cases = [];
// 3-arg calls get E_DEF; pass a 4th arg explicitly for env coverage.
const add = (fn, ...args) => cases.push({ fn, args: args.length === 3 ? [...args, E_DEF] : args });
const A = "openaiToClaudeRequest";
const B = "openaiToClaudeRequestForAntigravity";

// ============ body / model edge cases ============
add(A, "m", null, true);
add(A, "m", undefined, true);
add(A, "m", {}, true);
add(A, "m", { messages: [] }, true);
add(A, "m", { messages: null }, true);
add(A, "m", { messages: "not-array" }, true);
add(A, "m", { messages: [null, undefined, 0, "", false] }, true);
add(A, null, { messages: [{ role: "user", content: "hi" }] }, true);
add(A, 42, { messages: [{ role: "user", content: "hi" }] }, true);
add(A, { weird: "model" }, { messages: [{ role: "user", content: "hi" }] }, true);
add(A, "claude-opus-4-8", { messages: [{ role: "user", content: "hi" }] }, false);
add(A, "m", { messages: [{ role: "user", content: "hi" }] }, undefined);
add(A, "m", { messages: [{ role: "user", content: "hi" }] }, null);

// ============ temperature / stream passthrough ============
add(A, "m", { temperature: 0.5, messages: [] }, true);
add(A, "m", { temperature: undefined, messages: [] }, true);
add(A, "m", { temperature: null, messages: [] }, true);
add(A, "m", { temperature: "hot", messages: [] }, true);
add(A, "m", { messages: [] }, "yes-stream");

// ============ system extraction ============
add(A, "m", { messages: [{ role: "system", content: "be nice" }, { role: "user", content: "hi" }] }, true);
add(A, "m", { messages: [{ role: "system", content: [
  { type: "text", text: "line1" }, { type: "text", text: "line2" }, { type: "image_url", image_url: { url: "x" } },
] }, { role: "user", content: "hi" }] }, true);
add(A, "m", { messages: [{ role: "system", content: [] }, { role: "user", content: "hi" }] }, true);
add(A, "m", { messages: [{ role: "system", content: 42 }, { role: "user", content: "hi" }] }, true);
add(A, "m", { messages: [{ role: "system", content: null }, { role: "user", content: "hi" }] }, true);
add(A, "m", { messages: [{ role: "developer", content: "dev note" }, { role: "user", content: "hi" }] }, true);

// ============ role merging / tool_result separation ============
add(A, "m", { messages: [
  { role: "user", content: "u1" },
  { role: "user", content: "u2" },
  { role: "assistant", content: "a1" },
  { role: "assistant", content: "a2" },
] }, true);
add(A, "m", { messages: [
  { role: "tool", tool_call_id: "t1", content: "result1" },
  { role: "user", content: "after" },
] }, true);
add(A, "m", { messages: [
  { role: "user", content: [
    { type: "text", text: "look" },
    { type: "tool_result", tool_use_id: "tu1", content: "tr content" },
    { type: "text", text: "more" },
  ]},
] }, true);
add(A, "m", { messages: [
  { role: "user", content: [
    { type: "tool_result", tool_use_id: "tu1", content: "only result" },
  ]},
  { role: "assistant", content: [{ type: "tool_use", id: "tu1", name: "f", input: {} }] },
] }, true);
add(A, "m", { messages: [
  { role: "assistant", content: "", tool_calls: [] },
  { role: "assistant", content: null },
  { role: "assistant", content: [{ type: "thinking", text: "hmm", cache_control: { type: "ephemeral" } }] },
] }, true);
add(A, "m", { messages: [
  { role: "assistant", content: [
    { type: "text", text: "answer" },
    { type: "thinking", thinking: "secret", signature: "sig" },
  ], tool_calls: [
    { type: "function", id: "call_1", function: { name: "get_weather", arguments: "{\"city\":\"SF\"}" } },
    { type: "function", id: "call_2", function: { name: "bad_args", arguments: "not json {" } },
    { type: "other", function: { name: "skipped" } },
  ]},
  { role: "tool", tool_call_id: "call_1", content: [
    { type: "text", text: "sunny" },
    { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } },
    { type: "image_url", image_url: { url: "https://x/img.png" } },
    { type: "image", source: { type: "url", url: "https://y" } },
  ], is_error: true },
] }, true);
add(A, "m", { messages: [
  { role: "tool", tool_call_id: "t9", content: [
    { type: "image_url", image_url: { url: "data:application/pdf;base64,JVBERi0=" } },
    { type: "text", text: "" },
    { type: "unknown", x: 1 },
  ], status: "error" },
] }, true);
add(A, "m", { messages: [
  { role: "user", content: [
    { type: "file", file: { file_data: "data:application/pdf;base64,JVBERi0=" } },
    { type: "file", file: { file_data: "data:image/png;base64,QUJD" } },
    { type: "file", file: { file_data: "https://x/doc.pdf" } },
    { type: "file" },
  ]},
] }, true);
add(A, "m", { messages: [
  { role: "user", content: [
    { type: "image_url", image_url: { url: "data:application/pdf;base64,JVBERi0=" } },
    { type: "image_url", image_url: {} },
    { type: "image_url" },
    { type: "image_url", image_url: { url: "ftp://nope" } },
  ]},
] }, true);

// ============ cache_control on last assistant ============
add(A, "m", { messages: [
  { role: "user", content: "u" },
  { role: "assistant", content: [{ type: "thinking", text: "t" }, { type: "text", text: "a" }] },
  { role: "user", content: "u2" },
] }, true);
add(A, "m", { messages: [
  { role: "assistant", content: [{ type: "thinking", text: "only thinking" }] },
] }, true);
add(A, "m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "x", name: "f", input: {} }] },
  { role: "tool", tool_call_id: "x", content: "r" },
  { role: "assistant", content: "tail" },
] }, true);

// ============ response_format ============
add(A, "m", { response_format: { type: "json_object" }, messages: [] }, true);
add(A, "m", { response_format: { type: "json_schema", json_schema: { schema: { type: "object", properties: { a: { type: "string" } } } } }, messages: [] }, true);
add(A, "m", { response_format: { type: "json_schema" }, messages: [] }, true);
add(A, "m", { response_format: { type: "json_schema", json_schema: { schema: null } }, messages: [] }, true);
add(A, "m", { response_format: { type: "text" }, messages: [] }, true);
add(A, "m", { response_format: "json_object", messages: [] }, true);
add(A, "m", { response_format: null, messages: [] }, true);
add(A, "m", { response_format: { type: "json_schema", json_schema: { schema: { bad: undefined, nested: { f: () => {} } } } }, messages: [] }, true);

// ============ system + tools + tool_choice ============
add(A, "m", { messages: [{ role: "system", content: "sys" }], tools: [
  { type: "function", function: { name: "echo", description: "echoes", parameters: { type: "object" } } },
  { function: { name: "legacy", description: "no type" } },
  { type: "web_search_20250305", name: "search" },
  { type: "function" },
  { type: "function", function: {} },
  null, "junk", 42,
] }, true);
add(A, "m", { messages: [], tools: [
  { type: "function", function: { name: "a", parameters: null, input_schema: { type: "object", properties: { x: 1 } } } },
  { type: "function", function: { name: "b", description: 0, parameters: "notobj" } },
] }, true);
add(A, "m", { messages: [], tools: "not-array" }, true);
add(A, "m", { messages: [], tools: null }, true);
add(A, "m", { messages: [], tool_choice: "auto" }, true);
add(A, "m", { messages: [], tool_choice: "required" }, true);
add(A, "m", { messages: [], tool_choice: "none" }, true);
add(A, "m", { messages: [], tool_choice: { type: "function", function: { name: "forced" } } }, true);
add(A, "m", { messages: [], tool_choice: { type: "auto" } }, true);
add(A, "m", { messages: [], tool_choice: { type: "any" } }, true);
add(A, "m", { messages: [], tool_choice: { type: "tool", name: "t" } }, true);
add(A, "m", { messages: [], tool_choice: { type: "function" } }, true);
add(A, "m", { messages: [], tool_choice: { type: "bogus" } }, true);
add(A, "m", { messages: [], tool_choice: { function: { name: "x" }, type: "auto" } }, true);
add(A, "m", { messages: [], tool_choice: "bogus-string" }, true);
add(A, "m", { messages: [], tool_choice: 0 }, true);
add(A, "m", { messages: [], tool_choice: {} }, true);
add(A, "m", { messages: [], tool_choice: null }, true);

// ============ _toolNameMap / antigravity export ============
add(B, "m", { messages: [
  { role: "system", content: "user sys" },
  { role: "assistant", content: [{ type: "tool_use", id: "i", name: "n", input: {} }], tool_calls: [
    { type: "function", id: "c", function: { name: "toolA", arguments: "{}" } },
  ]},
  { role: "tool", tool_call_id: "c", content: "r" },
], tools: [
  { type: "function", function: { name: "toolA", parameters: { type: "object" } } },
] }, true);
add(B, "m", null, true);
add(B, "m", {}, true);
add(B, "m", { messages: [{ role: "user", content: "hi" }] }, true);

// duplicate tool names -> Map last-wins but size counts once
add(A, "m", { messages: [], tools: [
  { type: "function", function: { name: "dup" } },
  { type: "function", function: { name: "dup" } },
] }, true);

// thinking blocks on non-last assistant / mid-stream tool_use flush
add(A, "m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "a", name: "f", input: {} }, { type: "text", text: "after tool" }] },
  { role: "user", content: "next" },
] }, true);

// ============ env.maxOutput -> modelCeiling coverage ============
const BODY = { messages: [{ role: "user", content: "hi" }] };
for (const [i, e] of [E_HI, E_LO, E_ZERO, E_NULL, E_STR, E_OBJ, E_NONE, E_ARR, E_NUM, null, undefined].entries()) {
  add(A, "claude-opus-4-8", BODY, true, e);
  add(B, "m", BODY, false, e);
}
// ceiling interacts with max_tokens clamps
add(A, "m", { max_tokens: 200000, messages: [] }, true, E_HI);
add(A, "m", { max_tokens: 200000, messages: [] }, true, E_LO);
add(A, "m", { max_tokens: 100, tools: [{}], thinking: { budget_tokens: 50000 } }, true, E_HI);
add(A, "m", { max_tokens: 100, tools: [{}], thinking: { budget_tokens: 50000 } }, true, E_LO);
console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
