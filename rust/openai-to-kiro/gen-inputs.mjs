// Semantic inputs for openai-to-kiro record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now: <ms epoch>, uuids: [<uuid>, ...] } — replaces Date/uuidv4.

const E = { now: 1767225600000, uuids: ["11111111-2222-4333-8444-555555555555", "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"] }; // 2026-01-01T00:00:00Z
const E2 = { now: 951782400000, uuids: [] }; // 2000-02-29T00:00:00Z

const cases = [];
const add = (...args) => cases.push(args);

// --- body edge cases ---
add("m", null, true, null, E);
add("m", undefined, true, null, E);
add("m", {}, true, null, E);
add("m", { messages: null }, true, null, E);
add("m", { messages: "abc" }, true, null, E);
add("m", { messages: 5 }, true, null, E);
add("m", { messages: [] }, true, null, E);

// --- simple message shapes ---
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }] }, false, null, E);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: [{ type: "text", text: "a" }, { type: "text", text: "b" }] }] }, true, null, E);
add("claude-sonnet-4.5", { messages: [
  { role: "system", content: "sys prompt" },
  { role: "user", content: "hello" },
  { role: "assistant", content: "hi there" },
  { role: "user", content: "thanks" },
] }, false, null, E);

// --- tool calls / results ---
add("claude-sonnet-4.5", { messages: [
  { role: "user", content: "weather?" },
  { role: "assistant", content: "checking", tool_calls: [{ id: "t1", type: "function", function: { name: "get_weather", arguments: "{\"city\":\"Hanoi\"}" } }] },
  { role: "tool", tool_call_id: "t1", content: "sunny" },
  { role: "assistant", content: "It is sunny." },
] }, false, null, E);
add("claude-sonnet-4.5", { messages: [
  { role: "user", content: "go" },
  { role: "assistant", content: null, tool_calls: [{ type: "function", function: { name: "f1", arguments: "not json" } }, { name: "f2", input: { x: 1 } }] },
] }, true, null, E); // missing ids -> uuidv4 entropy
add("claude-sonnet-4.5", { messages: [
  { role: "user", content: [{ type: "tool_result", tool_use_id: "tu1", content: "res text", is_error: true }] },
  { role: "user", content: [{ type: "image", source: { type: "base64", media_type: "image/jpeg", data: "QUJD" } }, { type: "text", text: "look" }] },
] }, false, null, E);
add("claude-sonnet-4.5", { messages: [
  { role: "user", content: [{ type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } }, { type: "image_url", image_url: { url: "https://x.test/i.png" } }] },
] }, false, null, E);

// --- tools specs ---
add("claude-sonnet-4.5", {
  messages: [{ role: "user", content: "hi" }],
  tools: [{ type: "function", function: { name: "mcp__a__b", description: "d", parameters: { type: "object", properties: { x: { type: "string" } } } } }],
}, false, null, E);
add("claude-sonnet-4.5", {
  messages: [{ role: "user", content: "hi" }],
  tools: [{ type: "function", function: { name: "dup", parameters: {} } }, { type: "function", function: { name: "dup", parameters: {} } }, "junk", 42],
}, true, null, E);

// --- models: agentic / thinking / effort paths ---
add("claude-sonnet-4.5-agentic", { messages: [{ role: "user", content: "write a file" }] }, false, null, E);
add("claude-sonnet-4.5-thinking", { messages: [{ role: "user", content: "think" }], reasoning_effort: "high" }, false, null, E);
add("gpt-5.6", { messages: [{ role: "user", content: "hi" }], reasoning_effort: "xhigh" }, false, null, E);
add("claude-opus-4.5", { messages: [{ role: "user", content: "hi" }], output_config: { effort: "max" } }, false, null, E2);
add("claude-haiku-4.5", { messages: [{ role: "user", content: "hi" }], thinking: { type: "enabled", budget_tokens: 5000 } }, false, null, E);
add("auto", { messages: [{ role: "user", content: "hi" }] }, false, null, E);
add(123, { messages: [] }, true, null, E);
add(null, { messages: [] }, true, null, E);

// --- generation config ---
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }], temperature: 0.5, top_p: 0.9, max_tokens: 100 }, true, null, E);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }], temperature: "hot", top_p: null }, false, null, E2);

// --- credentials variants ---
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }] }, false,
  { providerSpecificData: { authMethod: "api_key", profileArn: "arn:custom" }, connectionId: "c1" }, E);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }] }, false,
  { providerSpecificData: { authMethod: "google" }, connectionId: "c2", rawHeaders: { "anthropic-beta": "interleaved-thinking-2025-05-14" } }, E);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }] }, false,
  { _clientSessionId: "sess-1", connectionId: "c3" }, E2);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }] }, false,
  { providerSpecificData: { authMethod: "idc" }, workspaceId: "ws-9" }, E);

// --- thinking triggers via headers / tags ---
add("claude-sonnet-4.5", { messages: [{ role: "system", content: "<thinking_mode>enabled</thinking_mode> do it" }, { role: "user", content: "hi" }] }, false, null, E);
add("claude-sonnet-4.5", { messages: [{ role: "user", content: "hi" }], system: "<thinking_mode>interleaved</thinking_mode>" }, false, null, E2);

// --- kitchen sink ---
add("claude-sonnet-4.5-agentic", {
  messages: [
    { role: "system", content: "You are helpful." },
    { role: "user", content: [{ type: "text", text: "hi" }, { type: "image_url", image_url: { url: "data:image/png;base64,iVBOR" } }] },
    { role: "assistant", content: "Let me check.", reasoning_content: "need tool", tool_calls: [{ id: "t1", type: "function", function: { name: "get_weather", arguments: "{\"city\":\"Hanoi\"}" } }] },
    { role: "tool", tool_call_id: "t1", content: "sunny 30C" },
    { role: "assistant", content: [{ type: "text", text: "It's sunny." }] },
    { role: "user", content: "and tomorrow?" },
  ],
  tools: [{ type: "function", function: { name: "get_weather", description: "weather", parameters: { type: "object", properties: { city: { type: "string" } } } } }],
  max_tokens: 8192, temperature: 0.7, top_p: 0.95, reasoning_effort: "high",
}, false, { providerSpecificData: { authMethod: "builder-id" }, connectionId: "k1", _clientSessionId: "conv-42" }, E2);

import { writeFileSync } from "node:fs";
const lines = cases.map((a) => JSON.stringify({ fn: "openaiToKiroRequest", args: a }));
writeFileSync(new URL("./gen-cases.jsonl", import.meta.url), lines.join("\n") + "\n");
console.log(cases.length, "cases");
