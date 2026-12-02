import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };
const MAP = (pairs) => ({ "$map": pairs });
const ST = (o) => ({ toolCalls: MAP([]), ...o });
const CH = (o) => ({ choices: [{ index: 0, delta: {}, finish_reason: null }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });

// ── falsy chunk / missing choices ──
push(null, {}, E); push(0, {}, E); push("", {}, E); push(false, {}, E); push(undefined, {}, E);
push({}, {}, E); push({ choices: [] }, {}, E); push({ choices: null }, {}, E);
push({ choices: [null] }, {}, E); push({ choices: [5] }, {}, E); push({ choices: "s" }, {}, E);
push(5, {}, E); push("s", {}, E); push([], {}, E); push(true, {}, E);
push(null, {}, null); push(null, {}, {});

// ── state edge ──
push(D({ content: "hi" }), null, E); push(D({ content: "hi" }), 5, E);
push(D({ content: "hi" }), "s", E); push(D({ content: "hi" }), [], E);

// ── usage tracking ──
push(CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), ST({}), E);
push(CH({ usage: { prompt_tokens: "10", completion_tokens: 5 } }), ST({}), E);
push(CH({ usage: { prompt_tokens: 10, completion_tokens: "5" } }), ST({}), E);
push(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: { cached_tokens: 3, cache_creation_tokens: 2 } } }), ST({}), E);
push(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: { cached_tokens: "3" } } }), ST({}), E);
push(CH({ usage: { prompt_tokens: 2, completion_tokens: 1, prompt_tokens_details: { cached_tokens: 3, cache_creation_tokens: 4 } } }), ST({}), E); // negative input
push(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: null } }), ST({}), E);
push(CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: 5 } }), ST({}), E);
push(CH({ usage: [] }), ST({}), E);
push(CH({ usage: "s" }), ST({}), E);
push(CH({ usage: null }), ST({}), E);
push(CH({ usage: { prompt_tokens: 10 } }), ST({ usage: { input_tokens: 1, output_tokens: 2 } }), E); // replaced

// ── message_start block ──
push(D({}), ST({}), E); // minimal: message_start only
push(D({}, { finish_reason: null }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 5 }), E); // no message_start
push(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 }), E);
push(D({}), ST({ messageStartSent: true }), E); // partial state
push(D({}), ST({ messageStartSent: 1 }), E); // truthy non-bool
push(CH({ id: "chatcmpl-abc12345", model: "m" }), ST({}), E);
push(CH({ id: "chatcmpl-x", model: "m" }), ST({}), E); // short id -> fallback
push(CH({ id: "chat", model: "m" }), ST({}), E); // "chat" -> fallback
push(CH({ id: "", model: "m" }), ST({}), E);
push(CH({ id: 5, model: "m" }), ST({}), E); // .replace TypeError
push(CH({ id: null, model: "m", extend_fields: { requestId: "req_12345678" } }), ST({}), E);
push(CH({ id: "chatcmpl-x", model: "m", extend_fields: { requestId: "req_12345678", traceId: "tr" } }), ST({}), E);
push(CH({ id: "chatcmpl-x", model: "m", extend_fields: { traceId: "tr_123456789" } }), ST({}), E);
push(CH({ id: "chatcmpl-x", model: "m", extend_fields: 5 }), ST({}), E);
push(CH({ id: "chatcmpl-x", model: "m", extend_fields: { requestId: 5 } }), ST({}), E); // falsy? 5 truthy non-string
push(CH({ id: "chatcmpl-x", model: null }), ST({}), E); // model fallback
push(CH({ id: "chatcmpl-x", model: 0 }), ST({}), E);
push(CH({ id: "chatcmpl-abcdefgh", model: "m", usage: { prompt_tokens: 3, completion_tokens: 1 } }), ST({}), E); // usage+start same chunk

// ── reasoning extraction ──
push(D({ reasoning_content: "think" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning: "r" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_content: "", reasoning: "r2" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_details: [{ text: "a" }, { content: "b" }, "c", {}, null, 5] }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_details: "s" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_details: [] }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_content: 5, reasoning: 6 }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E);
push(D({ reasoning_content: "t1", content: "c1" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: MAP([]) }), E); // both fire

// ── content ──
push(D({ content: "hi" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 }), E);
push(D({ content: "" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 }), E);
push(D({ content: 5 }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 }), E);
push(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: false }), E);
push(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2, textBlockClosed: true }), E);
push(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, textBlockStarted: true, textBlockIndex: 2 }), E); // closed undefined
push(D({ content: "x" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: "s", textBlockStarted: false }), E); // nextBlockIndex string -> ++ NaN?

// ── tool_calls ──
const TCB = (o) => ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, ...o });
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), TCB({}), E);
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "proxy_Read", arguments: "" } }] }), TCB({}), E);
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: 5, arguments: "" } }] }), TCB({}), E); // startsWith TypeError
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: null, arguments: "" } }] }), TCB({}), E); // name||"" -> ""
push(D({ tool_calls: [{ index: 0, id: "call_1" }] }), TCB({}), E); // no function
push(D({ tool_calls: [{ index: 0, id: "call_1", function: null }] }), TCB({}), E);
push(D({ tool_calls: [{ index: null, id: "c", function: { name: "n", arguments: "" } }] }), TCB({}), E); // ?? 0 -> 0? null->0
push(D({ tool_calls: [{ index: "", id: "c", function: { name: "n", arguments: "" } }] }), TCB({}), E); // "" stays
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "{\"a\":" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }), E);
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: 5 } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }), E); // truthy non-string concat
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([[0, "prev"]]) }), E); // append
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }), E); // falsy args skip
push(D({ tool_calls: [{ index: 7, id: "call_1", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([[0, { id: "call_1", name: "n", blockIndex: 3 }]]), toolArgBuffers: MAP([]) }), E); // idx miss -> no buffer
push(D({ tool_calls: [{ index: 0, function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: MAP([]) }), E); // no id -> no open; args->get miss
push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "n", arguments: "x" } }, { index: 0, id: "call_1", function: { name: "n2", arguments: "y" } }] }), TCB({}), E); // second tc same idx: has->skip open, args append to same
push(D({ tool_calls: "s" }), TCB({}), E); // for-of non-iterable
push(D({ tool_calls: 5 }), TCB({}), E);
push(D({ tool_calls: {} }), TCB({}), E);
push(D({ tool_calls: [null] }), TCB({}), E); // tc null -> tc.index TypeError
push(D({ tool_calls: [5] }), TCB({}), E);
push(D({ tool_calls: [{}] }), TCB({}), E); // no id/index/function
push(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: {} }), E); // toolCalls plain obj .has
push(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: 5 }), E);
push(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: 5 }), E); // toolArgBuffers non-map -> .get? lazy create only if falsy; 5 truthy -> .get not fn
push(D({ tool_calls: [{ index: 0, id: "c", function: { name: "n", arguments: "x" } }] }), TCB({ toolCalls: MAP([]), toolArgBuffers: null }), E); // falsy -> new Map

// ── finish_reason ──
for (const r of ["stop", "length", "tool_calls", "content_filter", "weird", 5, null]) {
  push(D({}, { finish_reason: r }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 }), E);
}
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, usage: { input_tokens: 3, output_tokens: 4 } }), E);
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, usage: 5 }), E); // truthy non-obj -> usage:5
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, usage: "s" }), E);
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, usage: null }), E); // -> default obj
// finish with toolCalls entries (buffered + unsanitized)
push(D({}, { finish_reason: "tool_calls" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }], [2, { id: "c2", name: "proxy_Read", blockIndex: 4 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":\"5000\",\"offset\":\"-3\",\"pages\":\"1-3\",\"file_path\":\"a.txt\"}"], [2, "not-json{{{"]])
}), E);
// finish with unsanitizable/valid sanitize paths
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":\"10\",\"offset\":\"5\",\"pages\":\"1-2\",\"file_path\":\"doc.PDF\"}"]])
}), E);
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":0,\"offset\":-5}"]])
}), E);
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "5"]]) // JSON.parse -> 5; sanitizeReadArgs on primitive
}), E);
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"pages\":\"x\"}"]]) // no file_path -> invalid -> delete
}), E);
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "proxy_Read", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, "{\"limit\":\"3000\"}"]])
}), E);
// finish: toolCalls non-Map -> for-of throws
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: {} }), E);
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, toolCalls: 5 }), E);
// finish: toolArgBuffers non-map -> ?.get throws? toolArgBuffers=5 truthy -> .get not fn
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]),
  toolArgBuffers: 5
}), E);
// finish: buffered empty string -> falsy skip
push(D({}, { finish_reason: "stop" }), TCB({
  toolCalls: MAP([[0, { id: "c1", name: "n", blockIndex: 1 }]]),
  toolArgBuffers: MAP([[0, ""]])
}), E);
// thinking+text+tool same chunk ordering
push(D({ reasoning_content: "r", content: "c", tool_calls: [{ index: 0, id: "t", function: { name: "f", arguments: "" } }] }, { finish_reason: "stop" }), TCB({}), E);
// repeated finish chunks (no finishReasonSent guard in this translator)
push(D({}, { finish_reason: "stop" }), ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0, finishReason: "length" }), E);

// ── sequences via carried state ──
{
  const s1 = TCB({});
  push(D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "Read", arguments: "" } }] }), s1, E);
  push(D({ tool_calls: [{ index: 0, function: { name: "Read", arguments: "{\"limit\":\"500\"}" } }] }), s1, E);
  push(D({ tool_calls: [{ index: 0, function: { arguments: "}" } }] }), s1, E);
  push(D({}, { finish_reason: "tool_calls" }), s1, E);
}
{
  const s2 = ST({ messageStartSent: true, messageId: "m", model: "mm", nextBlockIndex: 0 });
  push(D({ reasoning_content: "think" }), s2, E);
  push(D({ content: "answer" }), s2, E);
  push(D({}, { finish_reason: "length" }), s2, E);
}

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify({ fn: "openaiToClaudeResponse", args: c })).join("\n") + "\n");
console.log(cases.length, "cases");
