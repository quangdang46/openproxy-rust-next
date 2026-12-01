// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

const E = { now: 1700000000000 };
let pass = 0, fail = 0;
const cases = [];
const resp = (c, s, e = E) => cases.push([c, s, e]);
const J = (o) => JSON.stringify(o);
const SSE = (t, d) => `event:${t}\ndata:${J(d)}`;
const TNM = new Map([["sanitized", "client-name"]]);
const MID = () => ({ responseId: "r", created: 1, model: "m", chunkIndex: 2 });
const D = (o) => `data:${J(o)}`;

// falsy chunk / entropy
for (const c of [null, 0, "", false, undefined]) resp(c, {});
resp(null, {}, null); resp(null, {}, {}); resp(5, {}, { now: "x" });

// OpenAI pass-through
resp({ object: "chat.completion.chunk", choices: [{ delta: {} }] }, {});
resp({ object: "chat.completion.chunk" }, MID());
resp({ object: "chat.completion.chunk", choices: [] }, {});
resp({ object: "chat.completion.chunk", choices: "str" }, { toolNameMap: TNM });
resp({ object: "chat.completion.chunk", choices: [{}, null, 5] }, { toolNameMap: TNM });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "sanitized" } }, { function: { name: "other" } }, {}, null, { function: null }, { function: { name: 5 } }] } }] }, { toolNameMap: TNM });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "sanitized" } }] } }] }, { toolNameMap: new Map() });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] }, { toolNameMap: {} });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] }, { toolNameMap: 5 });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] }, { toolNameMap: { size: 1 } });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] }, null);
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "x" } }] } }] }, undefined);
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: 5 } }] } }] }, { toolNameMap: new Map([[5, "five"]]) });
resp({ object: "chat.completion.chunk", choices: [{ delta: { tool_calls: [{ function: { name: "n" } }] } }] }, { toolNameMap: TNM, responseId: "r", created: 1, chunkIndex: 0 });

// SSE string chunks
resp(SSE("assistantResponseEvent", { assistantResponseEvent: { content: "hi" } }), {});
resp(`:event-type:assistantResponseEvent\ndata:${J({ assistantResponseEvent: { content: "hi" } })}\n:content-type:application/json`, {});
resp(D({ assistantResponseEvent: { content: "hi" } }), MID());
resp(D({ content: "direct" }), {});
resp(`event:assistantResponseEvent\ndata:${J({ content: "ev" })}`, {});
resp(D({ assistantResponseEvent: {} }), {});
resp(D({ assistantResponseEvent: { content: "" } }), {});
resp(D({ assistantResponseEvent: { content: 0 } }), {});
resp(D({ assistantResponseEvent: { content: 5 } }), {});
resp(D({ assistantResponseEvent: null, content: "fb" }), {});
resp(D({ assistantResponseEvent: "str" }), {});
resp(D({ reasoningContentEvent: { text: "think" } }), {});
resp(SSE("reasoningContentEvent", { reasoningContentEvent: { text: "t" } }), {});
resp(D({ reasoningContentEvent: "raw" }), {});
resp(D({ reasoningContentEvent: { content: "c" } }), {});
resp(D({ reasoningContentEvent: { text: "", content: "fb" } }), {});
resp(D({ reasoningContentEvent: {} }), {});
resp(D({ reasoningContentEvent: { text: 5 } }), {});
resp(D({ reasoningContentEvent: null, text: "nt", content: "nc" }), {});
resp(D({ toolUseEvent: { toolUseId: "tu1", name: "fn", input: { a: 1 } } }), {});
resp(SSE("toolUseEvent", { toolUseEvent: { toolUseId: "tu2", name: "sanitized", input: [1] } }), { toolNameMap: TNM });
resp(D({ toolUseEvent: { name: "nofields" } }), {});
resp(D({ toolUseEvent: { toolUseId: "t", name: "n", input: "str" } }), {});
resp(D({ toolUseEvent: { toolUseId: "t", name: "n", input: null } }), {});
resp(D({ toolUseEvent: "str" }), {});
resp(D({ toolUseEvent: 5 }), {});
resp(D({ messageStopEvent: {} }), {});
resp(SSE("messageStopEvent", { messageStopEvent: {} }), { hadToolUse: true, responseId: "r", created: 1, chunkIndex: 0 });
resp(D({ done: true }), {});
resp(SSE("done", {}), MID());
resp(D({ messageStopEvent: {} }), { usage: { inputTokens: 3, outputTokens: 4 }, responseId: "r", created: 1, chunkIndex: 0 });
resp(D({ messageStopEvent: {} }), { usage: "str", responseId: "r", created: 1, chunkIndex: 0 });
resp(D({ messageStopEvent: {} }), { usage: [1], responseId: "r", created: 1, chunkIndex: 0 });
resp(D({ usageEvent: { inputTokens: 10, outputTokens: 5, cache_read_input_tokens: 2, cache_creation_input_tokens: 1 } }), {});
resp(D({ usageEvent: { inputTokens: 1, cachedTokens: 3 } }), {});
resp(D({ usageEvent: { inputTokens: 1, cached_tokens: 4 } }), {});
resp(D({ usageEvent: { inputTokens: 1, cache_read_input_tokens: 0, cachedTokens: 7 } }), {});
resp(D({ usageEvent: { inputTokens: 1, cache_read_input_tokens: -1, cachedTokens: 7 } }), {});
resp(D({ usageEvent: { inputTokens: "x", outputTokens: "y" } }), {});
resp(D({ usageEvent: {} }), {});
resp(D({ usageEvent: "str" }), {});
resp(D({ usageEvent: 5 }), {});
resp(D({ usageEvent: null, inputTokens: 8, outputTokens: 2 }), {});
resp(D({ unknownEvent: { x: 1 } }), {});
resp(D({ event: "assistantResponseEvent", assistantResponseEvent: { content: "via-event" } }), {});
resp(D({ event: "toolUseEvent", toolUseEvent: { toolUseId: "e1", name: "en" } }), {});
// malformed / edge strings
for (const s of ["", "\n\n\n", ": c\n: d", "data:", "data:   ", "data:not-json{{{", "event:foo\ndata:   \n   ", "data:" + J(5), "data:" + J("str"), "data:" + J(null), "event:a\nevent:b\ndata:" + J({ assistantResponseEvent: { content: "x" } }), "  event:assistantResponseEvent  \ndata:" + J({ assistantResponseEvent: { content: "x" } }), "data:{\"a\":1}\ndata:" + J({ assistantResponseEvent: { content: "last" } })]) resp(s, {});
// non-string non-openai chunks
for (const c of [5, true, [1, 2], { foo: "bar" }, { content: "obj" }]) resp(c, {});
// state edge (arrays excluded — named-prop wire limitation)
for (const s of [undefined, null, 5, "s", true]) {
  resp(D({ assistantResponseEvent: { content: "x" } }), s);
  resp(D({ messageStopEvent: {} }), s);
}
resp(D({ assistantResponseEvent: { content: "a" } }), { responseId: "r", chunkIndex: "x" });
resp(D({ assistantResponseEvent: { content: "a" } }), { responseId: "r", chunkIndex: "0" });
resp(D({ assistantResponseEvent: { content: "a" } }), { responseId: "r" });
resp(D({ toolUseEvent: { name: "sanitized" } }), { responseId: "r", chunkIndex: 0, toolNameMap: TNM });
resp(D({ assistantResponseEvent: { content: "a" } }), { responseId: "r", created: 1, model: "mm", chunkIndex: 0 });
resp(D({ assistantResponseEvent: { content: "a" } }), { responseId: "r", created: 1, model: 5, chunkIndex: 0 });
// sequences via state
resp(D({ toolUseEvent: { toolUseId: "t", name: "n" } }), { responseId: "r", created: 1, model: "m", chunkIndex: 1, hadToolUse: false });
resp(D({ messageStopEvent: {} }), { responseId: "r", created: 1, model: "m", chunkIndex: 2, hadToolUse: true, finishReason: "x" });
resp(D({ usageEvent: { inputTokens: 1, outputTokens: 1 } }), { responseId: "r", created: 1, model: "m", usage: { old: 1 } });
resp(D({ messageStopEvent: {} }), { responseId: "r", created: 1, model: "m", chunkIndex: 0, usage: { prompt_tokens: 5 } });

for (const [c, s, e] of cases) {
  let got, want, gerr, werr;
  try { got = rust.kiroToOpenAIResponse(c, s, e);
      if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) }; } catch (err) { gerr = err; }
  try { want = oracle.kiroToOpenAIResponse(c, s, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify([c, s]).slice(0, 200));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
