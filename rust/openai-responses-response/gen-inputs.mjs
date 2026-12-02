import { writeFileSync } from "node:fs";
const cases = [];
const push = (fn, ...args) => cases.push({ fn, args });
const E = { now: 1700000000000 };
const MAP = (pairs) => ({ "$map": pairs });
const SET = (items) => ({ "$set": items });
const A = "openaiToOpenAIResponsesResponse";
const B = "openaiResponsesToOpenAIResponse";

// chunk: {id?, choices:[{index, delta, finish_reason}], usage?}
const CH = (o) => ({ choices: [{ index: 0, delta: {}, finish_reason: null }], ...o });
const D = (delta, extra = {}) => CH({ choices: [{ index: 0, delta, finish_reason: null, ...extra }] });
// direction-A state helper — plain-object keyed buckets + Map/Set markers
const AS = (o) => ({
  started: true, responseId: "resp_x", created: 1700000000, seq: 0,
  reasoningId: null, reasoningIndex: null, reasoningBuf: "", reasoningDone: false,
  reasoningPartAdded: false, inThinking: false,
  msgItemAdded: {}, msgContentAdded: {}, msgTextBuf: {}, msgItemDone: {},
  funcNames: {}, funcCallIds: {}, funcItemAdded: {}, funcArgsBuf: {},
  funcItemDone: {}, funcArgsDone: {}, completedOutputItems: MAP([]),
  completedSent: false, responsesUsage: null, completionPending: false,
  targetFormat: "openai", customToolNames: SET([]),
  ...o,
});
// direction-B state helper
const BS = (o) => ({
  started: true, chatId: "chatcmpl-abc", created: 1700000000,
  toolCallIndex: 0, currentToolCallId: null,
  respToolChatIndex: MAP([]), respToolArgsEmitted: SET([]),
  finishReasonSent: false, finishReason: null, usage: null, model: "m",
  ...o,
});

// ═══ direction A: falsy / malformed chunks ═══
for (const c of [null, 0, "", false, undefined, 5, "s", [], true, {}]) {
  push(A, c, {});
}
// flush path (falsy chunk) with varied state
for (const s of [{}, AS({}), AS({ completedSent: true }), AS({ msgItemAdded: { "0": true }, msgItemDone: {}, msgTextBuf: {}, responseId: "r" }), AS({ reasoningId: "rs", reasoningIndex: 0, reasoningBuf: "b" }), AS({ funcCallIds: { "0": "c1" }, funcNames: { "0": "f" }, funcArgsBuf: {}, funcItemDone: {} }), AS({ completedOutputItems: 5 }), AS({ completedOutputItems: MAP([[2, {a:1}], [0, {b:2}]]) })]) {
  push(A, null, s);
}
// state edge cases on normal chunk
for (const s of [null, 5, "s", [], {}, undefined]) {
  push(A, D({ content: "hi" }), s);
}

// ═══ direction A: usage capture ═══
push(A, CH({ usage: { prompt_tokens: 10, completion_tokens: 5 } }), AS({}));
push(A, CH({ usage: { input_tokens: 7, output_tokens: 3 } }), AS({}));
push(A, CH({ usage: { prompt_tokens: "10", completion_tokens: 5 } }), AS({}));
push(A, CH({ usage: { prompt_tokens: 10, completion_tokens: 5, prompt_tokens_details: { cached_tokens: 3 }, completion_tokens_details: { reasoning_tokens: 2 } } }), AS({}));
push(A, CH({ usage: { input_tokens: 1, input_tokens_details: { cached_tokens: 4 }, output_tokens: 2, output_tokens_details: { reasoning_tokens: 1 } } }), AS({}));
push(A, CH({ usage: { prompt_tokens: 0, completion_tokens: 0 } }), AS({}));
push(A, CH({ usage: { prompt_tokens: 0, completion_tokens: 5 } }), AS({}));
push(A, CH({ usage: null }), AS({}));
push(A, CH({ usage: "s" }), AS({}));
push(A, CH({ usage: [] }), AS({}));
push(A, CH({ usage: { prompt_tokens_details: { cached_tokens: 9 } } }), AS({}));
push(A, CH({ usage: { prompt_tokens: 10 } }), AS({ responsesUsage: { input_tokens: 1, output_tokens: 1, total_tokens: 2 } }));
// usage-only trailer: choices empty + usage + completionPending
push(A, CH({ choices: [], usage: { prompt_tokens: 3, completion_tokens: 2 } }), AS({ completionPending: true }));
push(A, CH({ choices: [], usage: { prompt_tokens: 3, completion_tokens: 2 } }), AS({ completionPending: true, targetFormat: "claude" }));
push(A, CH({ choices: [] }), AS({}));
push(A, CH({ choices: null }), AS({}));
push(A, CH({ choices: "s" }), AS({}));
push(A, { usage: { prompt_tokens: 1, completion_tokens: 1 } }, AS({}));

// ═══ direction A: choices / delta edge ═══
push(A, CH({ choices: [null] }), AS({}));
push(A, CH({ choices: [5] }), AS({}));
push(A, CH({ choices: [{ index: "x", delta: { content: "c" } }] }), AS({}));
push(A, CH({ choices: [{ index: 2.7, delta: { content: "c" } }] }), AS({}));
push(A, CH({ choices: [{ delta: { content: "c" } }] }), AS({}));
push(A, CH({ choices: [{ index: 0 }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: null }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: 5 }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: "s" }] }), AS({}));
push(A, { id: "chatcmpl-1", choices: [{ index: 0, delta: { content: "x" } }] }, AS({}));
push(A, { id: 5, choices: [{ index: 0, delta: { content: "x" } }] }, AS({}));
push(A, { id: null, choices: [{ index: 0, delta: { content: "x" } }] }, AS({ started: false, responseId: "resp_seed" }));
push(A, { id: "", choices: [{ index: 0, delta: { content: "x" } }] }, AS({ started: false, responseId: null }));

// ═══ direction A: reasoning extraction ═══
push(A, D({ reasoning_content: "think" }), AS({}));
push(A, D({ reasoning: "r" }), AS({}));
push(A, D({ reasoning_content: "", reasoning: "r2" }), AS({}));
push(A, D({ reasoning_details: [{ text: "a" }, { content: "b" }, "c", {}, null, 5] }), AS({}));
push(A, D({ reasoning_details: "s" }), AS({}));
push(A, D({ reasoning_details: [] }), AS({}));
push(A, D({ reasoning_content: 5, reasoning: 6 }), AS({}));
push(A, D({ reasoning_content: "t1", content: "c1" }), AS({}));
push(A, D({ reasoning_content: "more" }), AS({ reasoningId: "rs_r_0", reasoningIndex: 0, reasoningBuf: "a", reasoningDone: false }));
push(A, D({ reasoning_content: "more" }), AS({ reasoningId: "rs_r_0", reasoningIndex: 0, reasoningBuf: "a", reasoningDone: true }));
push(A, D({ reasoning_content: "x" }), AS({ reasoningId: null, reasoningPartAdded: true }));
push(A, D({ reasoning_content: "x" }), AS({ started: false }));

// ═══ direction A: content / think tags ═══
push(A, D({ content: "hi" }), AS({}));
push(A, D({ content: "" }), AS({}));
push(A, D({ content: 5 }), AS({}));
push(A, D({ content: "<think>secret</think>answer" }), AS({}));
push(A, D({ content: "pre<think>mid" }), AS({}));
push(A, D({ content: "</think>after" }), AS({}));
push(A, D({ content: "a</think>b</think>c" }), AS({}));
push(A, D({ content: "<think>only" }), AS({ inThinking: true }));
push(A, D({ content: "inside" }), AS({ inThinking: true, reasoningId: "rs", reasoningIndex: 0, reasoningBuf: "" }));
push(A, D({ content: "x" }), AS({ msgItemAdded: { "0": true }, msgContentAdded: { "0": true }, msgTextBuf: { "0": "prev" } }));
push(A, D({ content: "x" }), AS({ msgItemAdded: { "0": true }, msgItemDone: { "0": true } }));
push(A, D({ content: "x" }), AS({ msgItemAdded: { "0": true }, msgTextBuf: { "0": 5 } }));
push(A, D({ content: "x" }), AS({ msgItemAdded: "s" }));
push(A, D({ content: "x" }), AS({ msgItemAdded: null }));
push(A, D({ content: "x" }), AS({ msgItemAdded: MAP([["0", true]]) }));
// content on second index
push(A, CH({ choices: [{ index: 1, delta: { content: "second" } }] }), AS({}));
push(A, CH({ choices: [{ index: "k", delta: { content: "stridx" } }] }), AS({}));
push(A, CH({ choices: [{ index: -1, delta: { content: "neg" } }] }), AS({}));

// ═══ direction A: tool_calls ═══
push(A, D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "get_weather", arguments: "" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "call_1", function: { name: "f", arguments: "{\"a\":" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, function: { name: "f", arguments: "{}" } }] }), AS({})); // no id
push(A, D({ tool_calls: [{ index: 0, id: "c1" }] }), AS({})); // no function
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f" } }] }), AS({})); // no arguments
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: 5, arguments: "x" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: null, arguments: "x" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: null }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: 5 }] }), AS({}));
push(A, D({ tool_calls: [{ index: "s", id: "c1", function: { name: "f", arguments: "a" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "{\"input\":\"ls\"}" } }] }), AS({ customToolNames: SET(["exec"]) }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "raw freeform" } }] }), AS({ customToolNames: SET(["exec"]) }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "{\"input\":5}" } }] }), AS({ customToolNames: SET(["exec"]) }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "not json {" } }] }), AS({ customToolNames: SET(["exec"]) }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "a" } }, { index: 1, id: "c2", function: { name: "g", arguments: "b" } }] }), AS({}));
push(A, D({ tool_calls: [] }), AS({}));
push(A, D({ tool_calls: "s" }), AS({}));
push(A, D({ tool_calls: 5 }), AS({}));
push(A, D({ tool_calls: {} }), AS({}));
push(A, D({ tool_calls: null }), AS({}));
push(A, D({ tool_calls: [null, 5, "s", {}] }), AS({}));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcNames: { "0": "prev" }, funcCallIds: { "0": "old" }, funcItemAdded: { "0": true }, funcArgsBuf: { "0": "buf" } }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcNames: { "0": "f" }, funcItemAdded: { "0": true }, customToolNames: SET(["f"]) }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcCallIds: { "0": "c1" }, funcNames: { "0": "f" }, funcItemAdded: { "0": true } }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ customToolNames: 5 }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ customToolNames: null }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcNames: "s" }));
push(A, D({ tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "x" } }] }), AS({ funcArgsBuf: { "0": 5 } }));
// tc.index variants
push(A, D({ tool_calls: [{ index: null, id: "c1", function: { name: "f" } }] }), AS({}));
push(A, D({ tool_calls: [{ index: undefined, id: "c1", function: { name: "f" } }] }), AS({}));
push(A, D({ tool_calls: [{}] }), AS({}));
push(A, D({ tool_calls: [5, "s", null] }), AS({}));

// ═══ direction A: finish_reason / completion ═══
push(A, CH({ choices: [{ index: 0, delta: { content: "done" }, finish_reason: "stop" }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ responsesUsage: { input_tokens: 1, output_tokens: 1, total_tokens: 2 } }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ targetFormat: "claude" }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ targetFormat: "openai", responsesUsage: null, completionPending: true }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "length" }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: 5 }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: { "0": true }, msgItemDone: { "0": true }, funcCallIds: { "1": "c" }, funcItemDone: {}, funcArgsBuf: {}, completedSent: true }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ completedOutputItems: MAP([[0, {x:1}], ["s", {y:2}], [1.5, {z:3}]]) }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: { "0": true }, msgContentAdded: {}, msgTextBuf: { "0": "t" }, responseId: "r", reasoningId: null }));
// finish with reasoning open
push(A, CH({ choices: [{ index: 0, delta: { reasoning_content: "r" }, finish_reason: "stop" }] }), AS({}));
// finish closes tool call with buffered args
push(A, CH({ choices: [{ index: 0, delta: { tool_calls: [{ index: 0, id: "c1", function: { name: "f", arguments: "{\"k\":1}" } }] }, finish_reason: "stop" }] }), AS({}));
push(A, CH({ choices: [{ index: 0, delta: { tool_calls: [{ index: 0, id: "c1", function: { name: "exec", arguments: "{\"input\":\"ls -la\"}" } }] }, finish_reason: "stop" }] }), AS({ customToolNames: SET(["exec"]) }));
// multi-index close loops
push(A, CH({ choices: [{ index: 0, delta: { content: "a" }, finish_reason: "stop" }] }), AS({ msgItemAdded: { "0": true, "2": true }, msgItemDone: {}, msgTextBuf: { "0": "t0", "2": "t2" }, funcCallIds: { "1": "c1" }, funcNames: { "1": "f" }, funcArgsBuf: { "1": "{}" }, funcItemDone: {} }));
// for..in over non-object msgItemAdded
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: "s" }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: 5 }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ msgItemAdded: null }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ funcCallIds: "s" }));
push(A, CH({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }] }), AS({ completedOutputItems: "s" }));

// ═══ direction B: falsy chunk / flush ═══
for (const c of [null, 0, "", false, undefined]) {
  push(B, c, {}, E); push(B, c, {}, null); push(B, c, {}, {});
}
push(B, null, BS({ finishReasonSent: true }), E);
push(B, null, BS({ started: false }), E);
push(B, null, BS({ started: true, finishReasonSent: false, toolCallIndex: 2, currentToolCallId: "x" }), E);
push(B, null, BS({ started: true, toolCallIndex: 0, currentToolCallId: null, chatId: "", created: 0, model: "" }), E);
push(B, null, BS({ started: true, usage: { prompt_tokens: 1 }, chatId: 5, created: "s", model: 7 }), E);
push(B, null, BS({ started: true, usage: "s" }), E);
push(B, null, BS({ started: true, usage: [] }), E);
push(B, null, BS({ started: true, toolCallIndex: "x" }), E);
push(B, null, "s", E); push(B, null, 5, E); push(B, null, [], E);
// flush with state.usage object incl markers
push(B, null, BS({ started: true, usage: MAP([["a", 1]]) }), E);

// ═══ direction B: event type extraction ═══
for (const c of [5, "s", [], {}, { type: null }, { type: 5 }, { event: "response.output_text.delta", delta: "via-event" }, { data: { delta: "via-data" }, type: "response.output_text.delta" }, { type: "response.output_text.delta" }, { type: "response.output_text.delta", data: null, delta: "top" }]) {
  push(B, c, BS({}), E);
}
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({}), E);
push(B, { type: "response.output_text.delta", delta: "" }, BS({}), E);
push(B, { type: "response.output_text.delta", delta: 0 }, BS({}), E);
push(B, { type: "response.output_text.delta", delta: "x" }, BS({ started: false }), E); // init path
push(B, { type: "response.output_text.delta", delta: "x" }, "s", E);
push(B, { type: "response.output_text.delta", delta: "x" }, null, E);
push(B, { type: "response.output_text.delta", delta: "x", data: { delta: "nested" } }, BS({}), E);
push(B, { type: "response.output_text.delta", data: { delta: "nested" } }, BS({}), E);
push(B, { event: "response.output_text.delta", data: { delta: "ev" } }, BS({}), E);
// data = chunk fallback: chunk itself is the payload
push(B, { type: "response.output_text.delta", delta: "self" }, BS({}), E);

// ═══ direction B: output_item.added (function_call / custom_tool_call) ═══
const ADD = (item, extra = {}) => ({ type: "response.output_item.added", item, ...extra });
push(B, ADD({ type: "function_call", call_id: "call_1", name: "get_weather", id: "fc_1" }), BS({}), E);
push(B, ADD({ type: "custom_tool_call", call_id: "call_2", name: "exec" }), BS({}), E);
push(B, ADD({ type: "function_call", name: "f" }), BS({}), E); // no call_id -> call_${now}
push(B, ADD({ type: "function_call", call_id: "c", name: "f" }, { item_id: "it_1" }), BS({}), E);
push(B, ADD({ type: "function_call", id: "i1", call_id: "c", name: "f" }, { item_id: "it_2" }), BS({}), E);
push(B, ADD({ type: "message", call_id: "c", name: "f" }), BS({}), E); // non-tool item
push(B, ADD(null), BS({}), E);
push(B, ADD(5), BS({}), E);
push(B, ADD({}), BS({}), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: MAP([["k", 7]]) }), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: MAP([["i1", 3]]) }), E); // id match
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }, { item_id: "i9" }), BS({ respToolChatIndex: MAP([["i9", 4]]) }), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: 5 }), E); // non-Map .has throws? has not called—get path? actually .has called -> TypeError
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ respToolChatIndex: null }), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f", id: undefined }), BS({ respToolChatIndex: MAP([["c1", 2]]) }), E); // key falls to item_id->call_id
push(B, ADD({ type: "function_call", call_id: "c1", name: "f", id: 0 }), BS({}), E); // falsy id
push(B, ADD({ type: "function_call", call_id: "", name: "f" }), BS({}), E); // falsy call_id -> call_now
push(B, ADD({ type: "function_call", call_id: "c1", name: "" }), BS({}), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: 5 }), BS({}), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ toolCallIndex: "x" }), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ toolCallIndex: -1 }), E);
push(B, ADD({ type: "function_call", call_id: "c1", name: "f" }), BS({ started: false }), E);
// second added with same key -> existing idx reused
push(B, ADD({ type: "function_call", id: "i1", call_id: "c2", name: "g" }), BS({ respToolChatIndex: MAP([["i1", 5]]) }), E);

// ═══ direction B: arguments delta ═══
const ARG = (delta, extra = {}) => ({ type: "response.function_call_arguments.delta", delta, ...extra });
push(B, ARG("{\"a\":"), BS({}), E);
push(B, ARG(""), BS({}), E);
push(B, ARG(0), BS({}), E);
push(B, ARG(null), BS({}), E);
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 2]]) }), E);
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", "s"]]) }), E);
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i9", 1]]) }), E); // miss -> fallback
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: 3, currentToolCallId: "c" }), E);
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: 0, currentToolCallId: null }), E); // fallback Math.max(0, 0)
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([]), toolCallIndex: "x", currentToolCallId: null }), E); // NaN
push(B, ARG("x"), BS({ respToolChatIndex: MAP([]), toolCallIndex: 1 }), E); // no item_id -> fallback
push(B, ARG("x", { item_id: "" }), BS({ respToolChatIndex: MAP([["", 9]]) }), E); // falsy item_id
push(B, ARG("x", { item_id: 0 }), BS({}), E);
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: null }), E); // ?.get -> undefined -> fallback
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: 5 }), E); // non-Map -> ?.get not a function
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E); // respToolArgsEmitted add
push(B, ARG("x", { item_id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: 5 }), E); // non-Set .add throws
push(B, { type: "response.custom_tool_call_input.delta", delta: "raw", item_id: "i1" }, BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
push(B, { type: "response.custom_tool_call_input.delta", delta: "raw" }, BS({}), E);
push(B, ARG("x"), "s", E);
push(B, { type: "response.function_call_arguments.delta" }, BS({}), E); // data=chunk, delta undefined->""
// data nested
push(B, { type: "response.function_call_arguments.delta", data: { delta: "d", item_id: "i2" } }, BS({ respToolChatIndex: MAP([["i2", 3]]) }), E);

// ═══ direction B: output_item.done ═══
const DONE = (item, extra = {}) => ({ type: "response.output_item.done", item, ...extra });
push(B, DONE({ type: "function_call", id: "i1", arguments: "{\"a\":1}" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
push(B, DONE({ type: "custom_tool_call", id: "i1", arguments: "{\"input\":\"ls\"}" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
push(B, DONE({ type: "function_call", id: "i1", arguments: "" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
push(B, DONE({ type: "function_call", id: "i1", arguments: "x" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: SET([1]) }), E); // already emitted -> null
push(B, DONE({ type: "function_call", id: "i1", arguments: "x" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: SET([9]) }), E);
push(B, DONE({ type: "function_call", id: "i1", arguments: 5 }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E); // non-string args -> skip
push(B, DONE({ type: "function_call", id: "i1" }), BS({ respToolChatIndex: MAP([["i1", 1]]) }), E);
push(B, DONE({ type: "function_call" }, { item_id: "i2" }), BS({ respToolChatIndex: MAP([["i2", 2]]) }), E);
push(B, DONE({ type: "function_call" }, { item_id: "i2" }), BS({ respToolChatIndex: MAP([["i2", 2]]), respToolArgsEmitted: SET([]) }), E); // key falsy -> fallback idx
push(B, DONE({ type: "message", id: "i1" }), BS({}), E);
push(B, DONE(null), BS({}), E);
push(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", 1]]), respToolArgsEmitted: 5 }), E); // non-Set .has throws
push(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: null }), E); // ?.get undefined -> ?? fallback
push(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", null]]) }), E); // stored null -> ?? fallback
push(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", 1]]), toolCallIndex: 0, currentToolCallId: null }), E);
push(B, DONE({ type: "function_call", id: "i1", arguments: "{}" }), BS({ respToolChatIndex: MAP([["i1", 1]]), toolCallIndex: 4 }), E);
push(B, { type: "response.output_item.done", data: { item: { type: "function_call", id: "i9", arguments: "z" } } }, BS({ respToolChatIndex: MAP([["i9", 6]]) }), E);

// ═══ direction B: response.completed / done ═══
const CMP = (resp, extra = {}) => ({ type: "response.completed", data: { response: resp }, ...extra });
push(B, CMP({ usage: { input_tokens: 10, output_tokens: 5 } }), BS({}), E);
push(B, CMP({ usage: { prompt_tokens: 8, completion_tokens: 4 } }), BS({}), E);
push(B, CMP({ usage: { input_tokens: 10, output_tokens: 5, input_tokens_details: { cached_tokens: 3 } } }), BS({}), E);
push(B, CMP({ usage: { input_tokens: 10, output_tokens: 5, cache_read_input_tokens: 2 } }), BS({}), E);
push(B, CMP({ usage: { input_tokens: "10", output_tokens: 5 } }), BS({}), E);
push(B, CMP({ usage: { input_tokens: 0, output_tokens: 5 } }), BS({}), E); // falsy -> prompt_tokens
push(B, CMP({ usage: { input_tokens: 0, output_tokens: 0 } }), BS({}), E);
push(B, CMP({ usage: null }), BS({}), E);
push(B, CMP({}), BS({}), E);
push(B, CMP(null), BS({}), E);
push(B, CMP({ usage: { input_tokens: 1, output_tokens: 2 } }), BS({ finishReasonSent: true, usage: { old: 1 } }), E); // usage still stored? no—only when !frSent path... actually usage stored BEFORE frSent check
push(B, CMP({ usage: { input_tokens: 1, output_tokens: 2 } }), BS({ finishReasonSent: true }), E);
push(B, { type: "response.done", data: { response: { usage: { input_tokens: 3, output_tokens: 1 } } } }, BS({}), E);
push(B, { type: "response.completed", response: { usage: { input_tokens: 3, output_tokens: 1 } } }, BS({}), E); // data=chunk -> chunk.response
push(B, { type: "response.completed", data: { response: { usage: { input_tokens: "x", output_tokens: "y" } } } }, BS({}), E); // string add -> "xy"?
push(B, { type: "response.completed", data: { response: { usage: { input_tokens: 1 } } } }, BS({ finishReasonSent: false, usage: MAP([["a",1]]) }), E); // state.usage marker object -> attached
push(B, CMP({ usage: { input_tokens: 1, output_tokens: 2, input_tokens_details: null, cache_read_input_tokens: "cr" } }), BS({}), E);

// ═══ direction B: error / failed ═══
const ERR = (error, extra = {}) => ({ type: "error", error, ...extra });
push(B, ERR({ message: "boom" }), BS({}), E);
push(B, ERR({ message: "" }), BS({}), E);
push(B, ERR({}), BS({}), E);
push(B, ERR("string error"), BS({}), E);
push(B, ERR(5), BS({}), E);
push(B, ERR(null), BS({}), E);
push(B, ERR({ message: 5 }), BS({}), E);
push(B, ERR({ code: "E1" }), BS({}), E); // no message -> JSON.stringify
push(B, { type: "response.failed", data: { response: { error: { message: "resp err" } } } }, BS({}), E);
push(B, { type: "error", data: { error: { message: "nested" } } }, BS({}), E);
push(B, ERR({ message: "x" }), BS({ finishReasonSent: true }), E);
push(B, { type: "error" }, BS({}), E); // no error anywhere -> null
push(B, { type: "response.failed", data: {} }, BS({}), E);

// ═══ direction B: reasoning summary delta ═══
push(B, { type: "response.reasoning_summary_text.delta", delta: "think" }, BS({}), E);
push(B, { type: "response.reasoning_summary_text.delta", delta: "" }, BS({}), E);
push(B, { type: "response.reasoning_summary_text.delta" }, BS({}), E);
push(B, { type: "response.reasoning_summary_text.delta", data: { delta: "d" } }, BS({}), E);
push(B, { type: "response.reasoning_summary_text.delta", delta: "x" }, BS({ started: false }), E);

// ═══ direction B: ignored events ═══
for (const t of ["response.created", "response.in_progress", "response.output_text.done", "response.content_part.added", "response.output_item.done.x", "response.reasoning_summary_text.done", "response.reasoning_summary_part.added", "response.completed.extra", "weird", "", null]) {
  push(B, { type: t, delta: "x" }, BS({}), E);
}
push(B, { type: "response.output_text.done", delta: "ignored" }, BS({ started: true }), E);

// ═══ direction B: state edge on normal events ═══
for (const s of [null, 5, "s", [], {}]) {
  push(B, { type: "response.output_text.delta", delta: "hi" }, s, E);
}
// init-state paths: started falsy variants
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false, respToolChatIndex: 5, respToolArgsEmitted: 5 }), E); // ??= keeps non-nullish!
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: 0 }), E);
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: "" }), E);
// entropy edge
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), null);
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), {});
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), { now: "s" });
push(B, { type: "response.output_text.delta", delta: "hi" }, BS({ started: false }), { now: null });
push(B, null, BS({ started: true, chatId: "", created: 0 }), { now: "notnum" });
push(B, null, BS({ started: true }), { now: 1e21 });

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify(c)).join("\n") + "\n");
console.log(cases.length, "cases");
