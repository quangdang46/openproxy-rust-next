import { writeFileSync } from "node:fs";
const cases = [];
const push = (fn, ...args) => cases.push({ fn, args });
const E = { now: 1700000000000 };
const MAP = (pairs) => ({ "$map": pairs });
const ST = (o) => ({ toolCalls: MAP([]), ...o });
const CH = (o) => ({ choices: [{ index: 0, delta: {} }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });

// ── kiroToClaudeResponse: string chunks ──
push("kiroToClaudeResponse", null, {}, E); push("kiroToClaudeResponse", "", {}, E);
push("kiroToClaudeResponse", "   ", {}, E); push("kiroToClaudeResponse", "[DONE]", {}, E);
push("kiroToClaudeResponse", "  [DONE]  ", {}, E); push("kiroToClaudeResponse", "data: [DONE]", {}, E);
push("kiroToClaudeResponse", "not json", {}, E); push("kiroToClaudeResponse", "{bad", {}, E);
push("kiroToClaudeResponse", "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}", {}, E);
push("kiroToClaudeResponse", "  data:{\"choices\":[{\"delta\":{\"content\":\"x\"}}]}  ", {}, E);
push("kiroToClaudeResponse", "data:notjson", {}, E);
push("kiroToClaudeResponse", "\"str\"", {}, E); push("kiroToClaudeResponse", "5", {}, E);
push("kiroToClaudeResponse", "null", {}, E); push("kiroToClaudeResponse", "true", {}, E);
push("kiroToClaudeResponse", "[1,2]", {}, E);

// ── falsy / malformed data ──
for (const c of [null, 0, "", false, undefined, 5, "s", [], {}, { choices: [] }, { choices: null }, { choices: [null] }, { choices: [5] }, { choices: "s" }]) {
  push("kiroToClaudeResponse", c, {}, E);
}
// state edges
for (const s of [undefined, null, 5, "s", true, [], {}]) {
  push("kiroToClaudeResponse", D({ content: "hi" }), s, E);
}
push("kiroToClaudeResponse", D({ content: "hi" }), {}, null); push("kiroToClaudeResponse", D({ content: "hi" }), {}, {});

// ── usage ──
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: 3, cache_creation_input_tokens: 2 } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, cache_read_input_tokens: "x", cache_creation_input_tokens: null, prompt_tokens_details: { cached_tokens: 4, cache_creation_tokens: 6 } } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: null } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: 5 } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: [] }), {}, E); push("kiroToClaudeResponse", CH({ usage: "s" }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: "10", completion_tokens: 5 } }), {}, E);
push("kiroToClaudeResponse", CH({ usage: { prompt_tokens: 10 } }), { usage: { input_tokens: 1 } }, E);

// ── message_start ──
push("kiroToClaudeResponse", D({}), ST({}));
push("kiroToClaudeResponse", D({}), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 5 }));
push("kiroToClaudeResponse", CH({ id: "chatcmpl-abc", model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: "chatcmpl-x", model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: "chat", model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: "", model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: 5, model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: null, model: "m" }), ST({}));
push("kiroToClaudeResponse", CH({ id: "chatcmpl-abcdefgh", model: null }), ST({}));
push("kiroToClaudeResponse", CH({ id: "chatcmpl-abcdefgh", model: 0 }), ST({}));
push("kiroToClaudeResponse", CH({ id: "chatcmpl-a-b-c", model: "m" }), ST({}));

// ── reasoning / content ──
const RS = () => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 });
push("kiroToClaudeResponse", D({ reasoning_content: "think" }), RS());
push("kiroToClaudeResponse", D({ reasoning: "r" }), RS());
push("kiroToClaudeResponse", D({ reasoning_content: "", reasoning: "r2" }), RS());
push("kiroToClaudeResponse", D({ reasoning_content: 0, reasoning: "r3" }), RS());
push("kiroToClaudeResponse", D({ reasoning_content: "t", content: "c" }), RS());
push("kiroToClaudeResponse", D({ content: "hi" }), RS());
push("kiroToClaudeResponse", D({ content: "" }), RS());
push("kiroToClaudeResponse", D({ content: 5 }), RS());
push("kiroToClaudeResponse", D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: false }));
push("kiroToClaudeResponse", D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: true }));
push("kiroToClaudeResponse", D({ reasoning_content: "r" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 1, textBlockClosed: false }));
push("kiroToClaudeResponse", D({ reasoning_content: "r" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: "s" }));

// ── tool_calls ──
const TCB = (o) => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, ...o });
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "sanitized", arguments: "" } }] }), TCB({ toolNameMap: MAP([["sanitized", "client-name"]]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "sanitized", arguments: "" } }] }), TCB({ _toolNameMap: MAP([["sanitized", "client-name"]]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: 5 }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: {} }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "x", arguments: "" } }] }), TCB({ toolNameMap: MAP([["x", "y"]]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: 5, arguments: "" } }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1" }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: null, id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: "", id: "c", function: { name: "n", arguments: "" } }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { name: "n", arguments: "x" } }] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "{\"a\":" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "more" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([[0, "prev"]]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: MAP([]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: 5 } }] }), TCB({ toolCalls: MAP([[0, { id: "c", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: {}, toolArgBuffers: MAP([]) }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: 5 }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: 5 }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: null }));
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: {} }));
push("kiroToClaudeResponse", D({ tool_calls: "s" }), TCB({})); push("kiroToClaudeResponse", D({ tool_calls: 5 }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: {} }), TCB({})); push("kiroToClaudeResponse", D({ tool_calls: true }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [null] }), TCB({})); push("kiroToClaudeResponse", D({ tool_calls: [5] }), TCB({}));
push("kiroToClaudeResponse", D({ tool_calls: [{}] }), TCB({})); push("kiroToClaudeResponse", D({ tool_calls: ["ab"] }), TCB({}));
// duplicate id — kiro does NOT check .has, always new block
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "" } }, { index: 0, id: "call_1", function: { name: "n", arguments: "" } }] }), TCB({}));
// no id, args only
push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { arguments: "x" } }] }), TCB({ toolCalls: MAP([[0, { id: "c", name: "n", blockIndex: 1 }]]), toolArgBuffers: MAP([]) }));

// ── finish_reason ──
for (const r of ["stop", "length", "tool_calls", "content_filter", "weird", 5, null, ""]) {
  push("kiroToClaudeResponse", D({}, { finish_reason: r }), TCB({}));
}
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: { input_tokens: 3, output_tokens: 4 } }));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: 5 }));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: "s" }));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ usage: null }));
push("kiroToClaudeResponse", D({}, { finish_reason: "tool_calls" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }], [2, { id: "c2", name: "m", blockIndex: 4 }]]),
  toolArgBuffers: MAP([[0, "{\"a\":1}"], [2, "raw-not-json"]])
}));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: MAP([[0, ""]])
}));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ toolCalls: {}, toolArgBuffers: MAP([]) }));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ toolCalls: 5 }));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]), toolArgBuffers: 5
}));
push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), TCB({ finishReason: "length" }));
push("kiroToClaudeResponse", D({ reasoning_content: "r", content: "c", tool_calls: [{ index: 0, id: "t", function: { name: "f", arguments: "" } }] }, { finish_reason: "stop" }), TCB({}));

// ── sequences via carried state ──
{
  const s1 = TCB({});
  push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "Read", arguments: "" } }] }), s1, E);
  push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { name: "Read", arguments: "{\"a\":" } }] }), s1, E);
  push("kiroToClaudeResponse", D({ tool_calls: [{ index: 0, function: { arguments: "1}" } }] }), s1, E);
  push("kiroToClaudeResponse", D({}, { finish_reason: "tool_calls" }), s1, E);
}
{
  const s2 = RS();
  push("kiroToClaudeResponse", D({ reasoning_content: "think" }), s2, E);
  push("kiroToClaudeResponse", D({ content: "answer" }), s2, E);
  push("kiroToClaudeResponse", D({}, { finish_reason: "length" }), s2, E);
}
{
  const s3 = ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0,
    thinkingBlockStarted: true, thinkingBlockIndex: 0, textBlockStarted: true, textBlockIndex: 1, textBlockClosed: false });
  push("kiroToClaudeResponse", D({ reasoning_content: "r2", content: "c2" }), s3, E);
  push("kiroToClaudeResponse", D({}, { finish_reason: "stop" }), s3, E);
}

// ── kiroToClaudeNonStreaming ──
push("kiroToClaudeNonStreaming", null, E); push("kiroToClaudeNonStreaming", 5, E);
push("kiroToClaudeNonStreaming", {}, E); push("kiroToClaudeNonStreaming", { choices: [] }, E);
push("kiroToClaudeNonStreaming", { choices: [null] }, E); push("kiroToClaudeNonStreaming", { choices: [5] }, E);
push("kiroToClaudeNonStreaming", { choices: "s" }, E); push("kiroToClaudeNonStreaming", "s", E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { content: "hi" } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { content: "" } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { content: 5 } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: "{\"a\":1}" } }] } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: "bad json" } }] } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "f", arguments: 5 } }] } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ function: { name: "f", arguments: "{}" } }] } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: "s" } }] }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "san", arguments: "{}" } }] } }], toolNameMap: { "$map": [["san", "orig"]] } }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "san", arguments: "{}" } }] } }], _toolNameMap: { "$map": [["san", "orig2"]] } }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { tool_calls: [{ id: "t1", function: { name: "x", arguments: "{}" } }] } }], toolNameMap: 5 }, E);
push("kiroToClaudeNonStreaming", { choices: [{ message: { content: "c", tool_calls: [null, 5, {}] } }] }, E);
push("kiroToClaudeNonStreaming", { model: "m", usage: { prompt_tokens: 10, completion_tokens: 5 }, choices: [{ finish_reason: "stop" }] }, E);
push("kiroToClaudeNonStreaming", { model: null, usage: { prompt_tokens: "x", completion_tokens: 5, cache_read_input_tokens: 3, cache_creation_input_tokens: 2 }, choices: [{ finish_reason: "length" }] }, E);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1, completion_tokens: 2, prompt_tokens_details: { cached_tokens: 4, cache_creation_tokens: 5 } }, choices: [{}] }, E);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1, completion_tokens: 2, prompt_tokens_details: null }, choices: [{}] }, E);
push("kiroToClaudeNonStreaming", { usage: null, choices: [{}] }, E);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{ finish_reason: "weird" }] }, E);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{ finish_reason: null }] }, E);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{}] }, null);
push("kiroToClaudeNonStreaming", { usage: { prompt_tokens: 1 }, choices: [{}] }, {});

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify(c)).join("\n") + "\n");
console.log(cases.length, "cases");
