import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };
const TNM = { "$map": [["sanitized", "client-name"]] };
const SSE = (type, data) => `event:${type}\ndata:${JSON.stringify(data)}`;
const SSE2 = (type, data) => `:event-type:${type}\ndata:${JSON.stringify(data)}\n:content-type:application/json`;

// ── falsy / entropy ──
push(null, {}, E); push(0, {}, E); push("", {}, E); push(false, {}, E); push(undefined, {}, E);
push(null, {}, null); push(null, {}, {});

// ── pass-through: openai chunk ──
push({ object: "chat.completion.chunk", choices: [{ delta: {} }] }, {}, E);
push({ object: "chat.completion.chunk" }, {}, E); // no choices → falls through to data path
push({ object: "chat.completion.chunk", choices: [] }, {}, E);
push({ object: "chat.completion.chunk", choices: [{}, {}] }, { responseId: "r", created: 1, chunkIndex: 2 }, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "sanitized" } }, { function: { name: "other" } }, { function: {} }, {}] } }] },
     { toolNameMap: TNM }, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "sanitized" } }] } }] },
     { toolNameMap: { "$map": [] } }, E); // size 0 → passthrough
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] },
     { toolNameMap: {} }, E); // plain object .size undefined → passthrough
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] },
     { toolNameMap: 5 }, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] },
     { toolNameMap: { size: 1 } }, E); // plain obj with size → transform but .get not fn → raw
push({ object: "chat.completion.chunk", choices: "not-array" }, { toolNameMap: TNM }, E); // .map throws
push({ object: "chat.completion.chunk", choices: [null, 5, "s"] }, { toolNameMap: TNM }, E);
push({ object: "chat.completion.chunk", choices: [{ delta: null }, { delta: { tool_calls: "str" } }, { delta: { tool_calls: [null, { function: null }] } }] }, { toolNameMap: TNM }, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "n" } }] } }] }, null, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "n" } }] } }] }, undefined, E);
push({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: 5 } }] } }] }, { toolNameMap: { "$map": [[5, "five"]] } }, E);

// ── string chunks: SSE parsing ──
push("event:assistantResponseEvent\ndata:" + JSON.stringify({ assistantResponseEvent: { content: "hi" } }), {}, E);
push(SSE("assistantResponseEvent", { assistantResponseEvent: { content: "hi" } }), {}, E);
push(SSE2("assistantResponseEvent", { assistantResponseEvent: { content: "hi" } }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "hi" } }), {}, E);
push("event:assistantResponseEvent\n\ndata:{\"assistantResponseEvent\":{\"content\":\"x\"}}", {}, E);
push("event:assistantResponseEvent\ndata:not-json{{{", {}, E);
push("event:foo\ndata:   \n   ", {}, E);
push("\n\n\n", {}, E);
push(": comment line\n:another", {}, E);
push("data:" + JSON.stringify(5), {}, E);
push("data:" + JSON.stringify("str"), {}, E);
push("data:" + JSON.stringify(null), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "c" } }), { responseId: "r", created: 1, chunkIndex: 2 }, E);
push("data:" + JSON.stringify({ content: "direct" }), {}, E);
push("event:assistantResponseEvent\ndata:" + JSON.stringify({ content: "ev-content" }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: {} }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "" } }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: 0 } }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: 5 } }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: null, content: "fb" }), {}, E);
push("data:" + JSON.stringify({ assistantResponseEvent: "str-content" }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: { text: "think" } }), {}, E);
push(SSE("reasoningContentEvent", { reasoningContentEvent: { text: "t" } }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: "raw-string" }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: { content: "c" } }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: { text: "", content: "fb" } }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: {} }), {}, E);
push("data:" + JSON.stringify({ reasoningContentEvent: { text: 5 } }), {}, E);
push("data:" + JSON.stringify({ toolUseEvent: { toolUseId: "tu1", name: "fn", input: { a: 1 } } }), {}, E);
push(SSE("toolUseEvent", { toolUseEvent: { toolUseId: "tu2", name: "sanitized", input: [1] } }), { toolNameMap: TNM }, E);
push("data:" + JSON.stringify({ toolUseEvent: { name: "nofields" } }), {}, E);
push("data:" + JSON.stringify({ toolUseEvent: { toolUseId: "t", name: "n", input: "str-input" } }), {}, E);
push("data:" + JSON.stringify({ toolUseEvent: { toolUseId: "t", name: "n", input: null } }), {}, E);
push("data:" + JSON.stringify({ toolUseEvent: "str-tooluse" }), {}, E);
push("data:" + JSON.stringify({ toolUseEvent: 5 }), {}, E);
push("data:" + JSON.stringify({ messageStopEvent: {} }), {}, E);
push(SSE("messageStopEvent", { messageStopEvent: {} }), { hadToolUse: true, responseId: "r", created: 1, chunkIndex: 0 }, E);
push("data:" + JSON.stringify({ done: true }), {}, E);
push(SSE("done", {}), { responseId: "r", created: 1, chunkIndex: 1 }, E);
push("data:" + JSON.stringify({ messageStopEvent: {} }), { usage: { inputTokens: 3, outputTokens: 4 }, responseId: "r", created: 1, chunkIndex: 0 }, E);
push("data:" + JSON.stringify({ messageStopEvent: {} }), { usage: "str", responseId: "r", created: 1, chunkIndex: 0 }, E);
push("data:" + JSON.stringify({ messageStopEvent: {} }), { usage: [1], responseId: "r", created: 1, chunkIndex: 0 }, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: 10, outputTokens: 5, cache_read_input_tokens: 2, cache_creation_input_tokens: 1 } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: 1, cachedTokens: 3 } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: 1, cached_tokens: 4 } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: 1, cache_read_input_tokens: 0, cachedTokens: 7 } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: 1, cache_read_input_tokens: -1, cachedTokens: 7 } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: { inputTokens: "x", outputTokens: "y" } }), {}, E);
push("data:" + JSON.stringify({ usageEvent: {} }), {}, E);
push("data:" + JSON.stringify({ usageEvent: "str" }), {}, E);
push("data:" + JSON.stringify({ usageEvent: 5 }), {}, E);
push("data:" + JSON.stringify({ unknownEvent: { x: 1 } }), {}, E);
push("data:" + JSON.stringify({ event: "assistantResponseEvent", assistantResponseEvent: { content: "via-event-field" } }), {}, E);
push("data:" + JSON.stringify({ event: "toolUseEvent", toolUseEvent: { toolUseId: "e1", name: "en" } }), {}, E);
// non-string non-object chunks
push(5, {}, E); push(true, {}, E); push([1, 2], {}, E);
push({ foo: "bar" }, {}, E);
push({ content: "obj-content" }, {}, E);
// state edge
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "x" } }), undefined, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "x" } }), null, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "x" } }), 5, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "x" } }), [], E);
push("data:" + JSON.stringify({ toolUseEvent: { name: "n" } }), { responseId: "r", chunkIndex: "x", toolNameMap: TNM }, E);
push("data:" + JSON.stringify({ toolUseEvent: { name: "sanitized" } }), { responseId: "r", chunkIndex: 0, toolNameMap: TNM }, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "a" } }), { responseId: "r", chunkIndex: 0 }, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "a" } }), { responseId: "r", chunkIndex: "0" }, E);
push("data:" + JSON.stringify({ assistantResponseEvent: { content: "a" } }), { responseId: "r" }, E);
push("data:{\"a\":1}\ndata:{\"assistantResponseEvent\":{\"content\":\"last\"}}", {}, E);
push("event:assistantResponseEvent\nevent:other\ndata:{\"assistantResponseEvent\":{\"content\":\"x\"}}", {}, E);
push("  event:assistantResponseEvent  \ndata:{\"assistantResponseEvent\":{\"content\":\"x\"}}", {}, E);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify({ fn: "kiroToOpenAIResponse", args: c })).join("\n") + "\n");
console.log(cases.length, "cases");
