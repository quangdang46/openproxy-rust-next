import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };
const TNM = { "$map": [["sanitized", "client-name"]] };
const TC = { "$map": [[0, { index: 0, id: "t1", type: "function", function: { name: "f", arguments: "" } }]] };
const ST = (o) => ({ toolCalls: { "$map": [] }, ...o });

// ── falsy chunk / entropy ──
push(null, {}, E); push(0, {}, E); push("", {}, E); push(false, {}, E); push(undefined, {}, E);
push(null, {}, null); push(null, {}, {}); push(null, {}, { now: undefined });

// ── unknown / missing event types ──
push({}, {}, E); push({ type: "bogus" }, {}, E); push({ type: 5 }, {}, E);
push(5, {}, E); push("s", {}, E); push([], {}, E);
push({ type: "message_start" }, null, E); push({ type: "message_start" }, 5, E);
push({ type: "message_start" }, [], E); push({ type: "content_block_delta" }, "s", E);

// ── message_start ──
push({ type: "message_start", message: { id: "msg_1", model: "claude-x", usage: { input_tokens: 10, cache_read_input_tokens: 5, cache_creation_input_tokens: 2, output_tokens: 99 } } }, {}, E);
push({ type: "message_start", message: { id: "msg_1", model: "claude-x" } }, {}, E);
push({ type: "message_start", message: null }, {}, E);
push({ type: "message_start" }, {}, E);
push({ type: "message_start", message: { usage: null } }, {}, E);
push({ type: "message_start", message: { usage: "s" } }, {}, E);
push({ type: "message_start", message: { usage: [] } }, {}, E);
push({ type: "message_start", message: { usage: { input_tokens: "10", cache_read_input_tokens: 5 } } }, {}, E);
push({ type: "message_start", message: { usage: { input_tokens: 10, cache_read_input_tokens: 0, cache_creation_input_tokens: 0 } } }, {}, E);
push({ type: "message_start", message: { id: 0, model: 5 } }, {}, E);
push({ type: "message_start", message: { id: "" } }, {}, E);
push({ type: "message_start", message: { id: "x" }, extra: 1 }, { pre: "keep" }, E);

// ── content_block_start ──
push({ type: "content_block_start", index: 0, content_block: { type: "text" } }, ST({}), E);
push({ type: "content_block_start", index: 0, content_block: { type: "server_tool_use" } }, ST({}), E);
push({ type: "content_block_start", index: 3, content_block: { type: "server_tool_use" } }, ST({}), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "sanitized" } }, ST({ toolNameMap: TNM }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, ST({ toolNameMap: TNM }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, ST({ toolNameMap: {} }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, ST({ toolNameMap: { "$map": [] } }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, ST({ toolNameMap: 5 }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, ST({ toolNameMap: null }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: 5 } }, ST({ toolNameMap: { "$map": [[5, "five"]] } }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, ST({ toolCallIndex: 7 }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, ST({ toolCallIndex: "3" }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, ST({ toolCallIndex: undefined }), E);
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, {}, E); // no toolCalls -> .set throws
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, ST({ toolCalls: {} }), E); // plain obj .set not fn
push({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, ST({ toolCalls: 5 }), E);
push({ type: "content_block_start", index: 1, content_block: null }, ST({}), E);
push({ type: "content_block_start", index: 1 }, ST({}), E);
push({ type: "content_block_start", index: 1, content_block: 5 }, ST({}), E);
push({ type: "content_block_start", index: 1, content_block: { type: "image" } }, ST({}), E);
push({ type: "content_block_start", index: 1, content_block: { type: "thinking" } }, ST({}), E);

// ── content_block_delta ──
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "hello" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: 5 } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "thinking_delta", thinking: "hmm" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "thinking_delta", thinking: "" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "{\"a\":" } }, ST({ toolCalls: TC }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "" } }, ST({ toolCalls: TC }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: 5 } }, ST({ toolCalls: TC }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [] } }), E); // no entry -> skip
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [[0, null]] } }), E); // null entry -> if(toolCall) skip
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [[0, 5]] } }), E); // .function undefined -> .arguments throws
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [[0, { function: null }]] } }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [[0, { index: "i", id: "id", function: { arguments: 5 } }]] } }), E); // 5+"x" -> "5x"
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: { "$map": [[0, { index: 1, id: "id2", function: { arguments: "" } }]] } }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, ST({ toolCalls: {} }), E); // .get not fn -> throws
push({ type: "content_block_delta", index: 0, delta: null }, ST({}), E);
push({ type: "content_block_delta", index: 0 }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "other" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta" } }, ST({}), E);
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "a" } }, ST({ serverToolBlockIndex: 0 }), E);
push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "a" } }, ST({ serverToolBlockIndex: -1 }), E);
push({ type: "content_block_delta", index: "0", delta: { type: "text_delta", text: "a" } }, ST({ serverToolBlockIndex: 0 }), E); // "0"!==0 -> not skipped
push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, {}, E); // no toolCalls

// ── content_block_stop ──
push({ type: "content_block_stop", index: 0 }, ST({}), E);
push({ type: "content_block_stop", index: 0 }, ST({ serverToolBlockIndex: 0, textBlockStarted: true }), E);
push({ type: "content_block_stop", index: 0 }, ST({ serverToolBlockIndex: -1 }), E);
push({ type: "content_block_stop", index: "0" }, ST({ serverToolBlockIndex: 0 }), E);

// ── message_delta ──
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "max_tokens" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "tool_use" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "stop_sequence" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "refusal" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: { explanation: "no" } } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: { explanation: "" } } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: null } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "weird" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: 5 } }, {}, E);
push({ type: "message_delta", delta: {} }, {}, E);
push({ type: "message_delta" }, {}, E);
push({ type: "message_delta", delta: null }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { input_tokens: 3, output_tokens: 4, cache_read_input_tokens: 1, cache_creation_input_tokens: 2 } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { input_tokens: "3", output_tokens: "4" } }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: "s" }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: [] }, {}, E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { output_tokens: 7 } },
     ST({ usage: { input_tokens: 2, output_tokens: 1, cache_read_input_tokens: 9, cache_creation_input_tokens: 8 } }), E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { input_tokens: 3, output_tokens: 4 } },
     ST({ usage: { prompt_tokens: 1, completion_tokens: 1, total_tokens: 2, input_tokens: 5, output_tokens: 6, cache_read_input_tokens: 7 } }), E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, ST({ usage: { input_tokens: 5, output_tokens: 6, cache_read_input_tokens: 7 } }), E); // usage but no chunk.usage -> keeps state.usage? JS: only updates if chunk.usage object
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, ST({ usage: 5 }), E); // state.usage truthy non-obj -> toOpenAIUsage null? state.usage=5 truthy -> if(state.usage) true -> toOpenAIUsage({input_tokens: 5.input_tokens||0...}) -> 5.input_tokens undefined -> ||0
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, ST({ usage: "s" }), E);
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, ST({ finishReasonSent: true }), E); // still pushes final? JS has no finishReasonSent check in message_delta!
push({ type: "message_delta", delta: { stop_reason: "end_turn" } }, ST({ toolCalls: TC, usage: { input_tokens: 1, output_tokens: 2 } }), E);

// ── message_stop ──
push({ type: "message_stop" }, {}, E);
push({ type: "message_stop" }, ST({ finishReasonSent: true }), E);
push({ type: "message_stop" }, ST({ finishReason: "length" }), E);
push({ type: "message_stop" }, ST({ toolCalls: TC }), E);
push({ type: "message_stop" }, ST({ toolCalls: { "$map": [] } }), E);
push({ type: "message_stop" }, ST({ toolCalls: {} }), E); // .size undefined -> not >0 -> stop
push({ type: "message_stop" }, ST({ usage: { input_tokens: 3, output_tokens: 4 } }), E);
push({ type: "message_stop" }, ST({ usage: "s" }), E);
push({ type: "message_stop" }, ST({ usage: 5 }), E);
push({ type: "message_stop" }, ST({ usage: null }), E);
push({ type: "message_stop" }, ST({ finishReason: "", toolCalls: { "$map": [[0, {}]] } }), E); // "" falsy -> toolCalls.size>0 -> tool_calls
push({ type: "message_stop" }, ST({ finishReason: 0, toolCalls: { "$map": [] } }), E);

// ── sequences (state carry-over within one args set is per-call; multi-call
//    sequences exercised by parity/fuzz) ──
push({ type: "content_block_start", index: 0, content_block: { type: "tool_use", id: "a", name: "n" } },
     ST({ toolNameMap: TNM, toolCallIndex: 0 }), E);
push({ type: "message_start", message: { id: "m", model: "mm", usage: { input_tokens: 1 } } },
     ST({ finishReasonSent: true, serverToolBlockIndex: 5 }), E);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify({ fn: "claudeToOpenAIResponse", args: c })).join("\n") + "\n");
console.log(cases.length, "cases");
