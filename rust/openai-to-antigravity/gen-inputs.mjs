// Input generator for openai-to-antigravity — covers the full semantic
// surface: falsy chunks, usage-only, reasoning aliases, tool-call
// accumulation across state, finish emission, toolNameMap, proto-member
// finish reasons, primitive/exotic state, non-iterable tool_calls.
import { writeFileSync } from "node:fs";

const cases = [];
const push = (...args) => cases.push(args);

// ── chunk shapes ──────────────────────────────────────────────────────────
push(null, {}, { now: 1700000000000 });
push(0, {}, { now: 1 });
push("", {}, { now: 1 });
push(false, {}, { now: 1 });
push({}, {}, { now: 1700000000000 });
push({ usage: { prompt_tokens: 3 } }, {}, { now: 5 }); // no choices → state._usage
push({ usage: { prompt_tokens: 3 }, choices: [] }, {}, { now: 5 });
push({ choices: [null] }, {}, { now: 5 }); // falsy choice → usage path
push({ choices: [0] }, { _usage: { total_tokens: 9 } }, { now: 5 });
push({ choices: [{}] }, {}, { now: 1700000000000 }); // empty delta → null resp
push({ id: "c1", model: "m1", choices: [{ delta: { content: "hi" } }] }, {}, { now: 42 });
push({ id: "", model: "", choices: [{ delta: { content: "x" } }] }, {}, { now: 99 }); // resp_ fallback
push({ model: "m", choices: [{ delta: { content: "a" }, finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [{ delta: { reasoning_content: "think" } }] }, {}, { now: 7 });
push({ choices: [{ delta: { reasoning: "r1", reasoning_details: [{ type: "reasoning.text", text: "d1" }] } }] }, {}, { now: 7 });
push({ choices: [{ delta: { content: "c", reasoning_content: "t" } }] }, {}, { now: 7 });
push({ choices: [{ delta: { content: 5 } }] }, {}, { now: 7 }); // non-string content passthrough
push({ choices: [{ delta: { content: "" } }] }, {}, { now: 7 }); // empty content → null
push({ choices: [{ delta: { content: "x" }, finish_reason: "length" }] }, {}, { now: 7 });
push({ choices: [{ delta: {}, finish_reason: "tool_calls" }] }, {}, { now: 7 });
push({ choices: [{ delta: {}, finish_reason: "content_filter" }] }, {}, { now: 7 });
push({ choices: [{ delta: {}, finish_reason: "weird" }] }, {}, { now: 7 }); // → STOP
// proto-member finish reasons — reasonMap[x] hits Object.prototype
for (const fr of ["toString", "constructor", "__proto__", "valueOf", "hasOwnProperty", "__defineGetter__", "bogus"]) {
  push({ choices: [{ delta: { content: "x" }, finish_reason: fr }] }, {}, { now: 7 });
}
push({ choices: [{ delta: {}, finish_reason: 5 }] }, {}, { now: 7 }); // numeric finish → key "5"
push({ choices: [{ delta: {}, finish_reason: {} }] }, {}, { now: 7 }); // object finish → "[object Object]"
// usage metadata variants
push({ choices: [{ delta: { content: "x" }, finish_reason: "stop" }], usage: { prompt_tokens: 1, completion_tokens: 2, total_tokens: 3 } }, {}, { now: 7 });
push({ choices: [{ delta: { content: "x" }, finish_reason: "stop" }], usage: { prompt_tokens: 0, completion_tokens: "", total_tokens: null, completion_tokens_details: { reasoning_tokens: 4 }, prompt_tokens_details: { cached_tokens: 2 } } }, {}, { now: 7 });
push({ choices: [{ delta: { content: "x" }, finish_reason: "stop" }], usage: "str" }, {}, { now: 7 });
push({ choices: [{ delta: { content: "x" } }] }, { _usage: { prompt_tokens: 8, total_tokens: 10 } }, { now: 7 }); // state._usage fallback
push({ choices: [{ delta: { content: "x" }, finish_reason: "stop" }], usage: 0 }, { _usage: { total_tokens: 4 } }, { now: 7 }); // falsy chunk.usage → state._usage
// ── tool_calls accumulation ───────────────────────────────────────────────
const tc1 = { index: 0, id: "call_1", function: { name: "get_", arguments: '{"a":' } };
const tc2 = { index: 0, function: { name: "weather", arguments: '1}' } };
push({ choices: [{ delta: { tool_calls: [tc1] } }] }, {}, { now: 7 });
push({ choices: [{ delta: { tool_calls: [tc2] }, finish_reason: "tool_calls" }] },
     { _toolCallAccum: { "0": { id: "call_1", name: "get_", arguments: '{"a":' } } },
     { now: 7 });
// multi-index, out-of-order keys (Object.keys ordering)
push({ choices: [{ delta: { tool_calls: [
  { index: 2, id: "b", function: { name: "f2", arguments: "{}" } },
  { index: 0, id: "a", function: { name: "f0", arguments: "[]" } },
  { index: 10, id: "c", function: { name: "f10", arguments: "1" } },
] }, finish_reason: "stop" }] }, {}, { now: 7 });
// invalid JSON args → {}
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "not json" } }] }, finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "" } }] }, finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "1e999" } }] }, finish_reason: "stop" }] }, {}, { now: 7 }); // Infinity arg
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "null" } }] }, finish_reason: "stop" }] }, {}, { now: 7 });
// arguments as non-string (+= coercion)
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: 5 } }] }, finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: 7, arguments: "x" } }] }, finish_reason: "stop" }] }, {}, { now: 7 }); // name += number
// toolNameMap — $map marker (JS Map on the wire)
push({ choices: [{ delta: { tool_calls: [{ index: 0, id: "i", function: { name: "cloaked", arguments: "{}" } }] }, finish_reason: "tool_calls" }] },
     { toolNameMap: { $map: [["cloaked", "real_name"]] } }, { now: 7 });
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "{}" } }] }, finish_reason: "stop" }] },
     { toolNameMap: { $map: [["other", "x"]] } }, { now: 7 }); // miss → fallback
push({ choices: [{ delta: { tool_calls: [{ index: 0, function: { name: "f", arguments: "{}" } }] }, finish_reason: "stop" }] },
     { toolNameMap: {} }, { now: 7 }); // non-Map → TypeError
// exotic tool_calls iterables
push({ choices: [{ delta: { tool_calls: "ab" }, finish_reason: "stop" }] }, {}, { now: 7 }); // string iterates chars
push({ choices: [{ delta: { tool_calls: {} } }] }, {}, { now: 7 }); // non-iterable → TypeError
push({ choices: [{ delta: { tool_calls: 5 } }] }, {}, { now: 7 });
push({ choices: [{ delta: { tool_calls: [] } }] }, {}, { now: 7 }); // empty array truthy → null resp
push({ choices: [{ delta: { tool_calls: [null] }, finish_reason: "stop" }] }, {}, { now: 7 }); // tc=null → TypeError on tc.index
push({ choices: [{ delta: { tool_calls: [{ index: null, function: { name: "f", arguments: "{}" } }] }, finish_reason: "stop" }] }, {}, { now: 7 }); // ?? → 0
push({ choices: [{ delta: { tool_calls: [{ index: "1.5", function: { name: "f", arguments: "{}" } }] }, finish_reason: "stop" }] }, {}, { now: 7 }); // float-string key
push({ choices: [{ delta: { tool_calls: [{ index: {}, function: { name: "f", arguments: "{}" } }] }, finish_reason: "stop" }] }, {}, { now: 7 }); // object key → "[object Object]"
// state edge cases
push({ choices: [{ delta: { content: "x" } }] }, null, { now: 7 }); // state=null → TypeError on _toolCallAccum
push({ choices: [{ delta: { content: "x" } }] }, 5, { now: 7 }); // state=number → strict TypeError
push({ choices: [{ delta: { content: "x" } }] }, "s", { now: 7 });
push({ usage: { prompt_tokens: 1 } }, 5, { now: 7 }); // !choice + usage + primitive state → _usage assign TypeError
push({ choices: [{ delta: { content: "x" } }] }, { _toolCallAccum: 5 }, { now: 7 }); // truthy non-object accum → index ops TypeError
push({ choices: [{ delta: { content: "x" } }] }, { _responseId: "preset", _modelVersion: "pm", _toolCallAccum: { "9": { id: "z", name: "n", arguments: "{}" } } }, { now: 7 }); // pre-seeded state preserved
// chunk primitive truthy
push(5, {}, { now: 7 });
push("str", {}, { now: 7 });
push(true, {}, { now: 7 });
// delta non-object
push({ choices: [{ delta: 5, finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [{ delta: "txt", finish_reason: "stop" }] }, {}, { now: 7 });
push({ choices: [5] }, {}, { now: 7 }); // primitive truthy choice
// choices non-array
push({ choices: { 0: { delta: { content: "x" } } } }, {}, { now: 7 }); // object.choices?.[0] → undefined → !choice
push({ choices: "ab" }, {}, { now: 7 }); // string choices → "a" truthy → delta undefined

const lines = cases.map((a) => JSON.stringify(a)).join("\n") + "\n";
writeFileSync(new URL("./inputs.jsonl", import.meta.url), lines);
console.log("wrote", cases.length, "cases");
