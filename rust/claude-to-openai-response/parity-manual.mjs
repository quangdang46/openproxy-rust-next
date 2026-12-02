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
const TC0 = () => new Map([[0, { index: 0, id: "t1", type: "function", function: { name: "f", arguments: "" } }]]);
const TNM = new Map([["sanitized", "client-name"]]);

// falsy chunk / entropy
for (const c of [null, 0, "", false, undefined]) resp(c, {});
resp(null, {}, null); resp(null, {}, {}); resp(5, {}, { now: "x" });
resp(null, null, null);

// unknown events / primitives
for (const c of [{}, { type: "bogus" }, { type: 5 }, 5, "s", [], true]) resp(c, {});

// state edge — non-object states (arrays excluded: named-prop wire limit)
for (const s of [undefined, null, 5, "s", true]) {
  resp({ type: "message_start", message: { id: "m" } }, s);
  resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "x" } }, s);
  resp({ type: "message_stop" }, s);
  resp({ type: "bogus" }, s);
}

// message_start
resp({ type: "message_start", message: { id: "msg_1", model: "claude-x", usage: { input_tokens: 10, cache_read_input_tokens: 5, cache_creation_input_tokens: 2, output_tokens: 99 } } }, {});
resp({ type: "message_start", message: { id: "msg_1", model: "claude-x" } }, {});
resp({ type: "message_start", message: null }, {});
resp({ type: "message_start" }, {});
resp({ type: "message_start", message: { usage: [] } }, {});
resp({ type: "message_start", message: { usage: { input_tokens: "10", cache_read_input_tokens: 5 } } }, {});
resp({ type: "message_start", message: { id: 0, model: 5 } }, { pre: 1 });
resp({ type: "message_start", message: { id: "x" } }, { toolCalls: TC0(), extra: "keep" });

// content_block_start
resp({ type: "content_block_start", index: 0, content_block: { type: "text" } }, {});
resp({ type: "content_block_start", index: 3, content_block: { type: "server_tool_use" } }, {});
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "sanitized" } }, { toolCalls: new Map(), toolNameMap: TNM });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, { toolCalls: new Map(), toolNameMap: {} });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "raw" } }, { toolCalls: new Map(), toolNameMap: 5 });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: 5 } }, { toolCalls: new Map(), toolNameMap: new Map([[5, "five"]]) });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, { toolCalls: new Map(), toolCallIndex: 7 });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, { toolCalls: new Map(), toolCallIndex: "3" });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, { toolCalls: new Map() });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, {});
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, { toolCalls: {} });
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t1", name: "x" } }, { toolCalls: 5 });
resp({ type: "content_block_start", index: 1, content_block: null }, {});
resp({ type: "content_block_start", index: 1, content_block: { type: "image" } }, {});
resp({ type: "content_block_start", index: 1, content_block: { type: "tool_use", id: "t2", name: "n" } }, { toolCalls: TC0(), toolCallIndex: 0 });

// content_block_delta
resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "hello" } }, {});
resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "" } }, {});
resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: 5 } }, {});
resp({ type: "content_block_delta", index: 0, delta: { type: "thinking_delta", thinking: "hmm" } }, {});
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "{\"a\":" } }, { toolCalls: TC0() });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: 5 } }, { toolCalls: new Map([[0, { index: 0, id: "i", function: { arguments: "" } }]]) });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, { toolCalls: new Map() });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, { toolCalls: new Map([[0, 5]]) });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, { toolCalls: new Map([[0, { function: null }]]) });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, { toolCalls: new Map([[0, { index: "i", id: "id", function: { arguments: 5 } }]]) });
resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "x" } }, { toolCalls: {} });
resp({ type: "content_block_delta", index: 0, delta: null }, {});
resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "a" } }, { serverToolBlockIndex: 0 });
resp({ type: "content_block_delta", index: "0", delta: { type: "text_delta", text: "a" } }, { serverToolBlockIndex: 0 });
resp({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "a" } }, {});

// content_block_stop
resp({ type: "content_block_stop", index: 0 }, {});
resp({ type: "content_block_stop", index: 0 }, { serverToolBlockIndex: 0, textBlockStarted: true });
resp({ type: "content_block_stop", index: "0" }, { serverToolBlockIndex: 0 });

// message_delta
for (const r of ["end_turn", "max_tokens", "tool_use", "stop_sequence", "refusal", "weird", 5]) {
  resp({ type: "message_delta", delta: { stop_reason: r } }, {});
}
resp({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: { explanation: "no" } } }, {});
resp({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: { explanation: "" } } }, {});
resp({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: null } }, {});
resp({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { input_tokens: 3, output_tokens: 4, cache_read_input_tokens: 1, cache_creation_input_tokens: 2 } }, {});
resp({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { input_tokens: "3", output_tokens: "4" } }, {});
resp({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: "s" }, {});
resp({ type: "message_delta", delta: { stop_reason: "end_turn" } }, { usage: { input_tokens: 5, output_tokens: 6, cache_read_input_tokens: 7 } });
resp({ type: "message_delta", delta: { stop_reason: "end_turn" } }, { usage: 5 });
resp({ type: "message_delta", delta: { stop_reason: "end_turn" } }, { usage: "s" });
resp({ type: "message_delta", delta: { stop_reason: "end_turn" }, usage: { output_tokens: 7 } }, { usage: { input_tokens: 2, output_tokens: 1, cache_read_input_tokens: 9, cache_creation_input_tokens: 8 } });
resp({ type: "message_delta", delta: { stop_reason: "end_turn" } }, { finishReasonSent: true });

// message_stop
resp({ type: "message_stop" }, {});
resp({ type: "message_stop" }, { finishReasonSent: true });
resp({ type: "message_stop" }, { finishReason: "length" });
resp({ type: "message_stop" }, { toolCalls: TC0() });
resp({ type: "message_stop" }, { toolCalls: new Map() });
resp({ type: "message_stop" }, { toolCalls: {} });
resp({ type: "message_stop" }, { usage: { input_tokens: 3, output_tokens: 4 } });
resp({ type: "message_stop" }, { usage: "s" });
resp({ type: "message_stop" }, { usage: 5 });
resp({ type: "message_stop" }, { finishReason: "", toolCalls: new Map([[0, {}]]) });

// sequences via carried state
{
  const s1 = { toolCalls: new Map(), toolNameMap: TNM, toolCallIndex: 0 };
  resp({ type: "content_block_start", index: 0, content_block: { type: "tool_use", id: "a", name: "sanitized" } }, s1);
  resp({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: "{\"x\":" } }, s1);
  resp({ type: "message_delta", delta: { stop_reason: "tool_use" }, usage: { output_tokens: 2 } }, s1);
  resp({ type: "message_stop" }, s1);
}
{
  const s2 = {};
  resp({ type: "message_start", message: { id: "m", model: "mm", usage: { input_tokens: 1, cache_read_input_tokens: 2 } } }, s2);
  resp({ type: "content_block_delta", index: 0, delta: { type: "thinking_delta", thinking: "t" } }, s2);
  resp({ type: "content_block_stop", index: 0 }, s2);
  resp({ type: "message_delta", delta: { stop_reason: "refusal", stop_details: { explanation: "blocked" } }, usage: { output_tokens: 0 } }, s2);
  resp({ type: "message_stop" }, s2);
}

for (const [c, s, e] of cases) {
  let got, want, gerr, werr;
  try {
    got = rust.claudeToOpenAIResponse(c, s, e);
    if (got && typeof got === "object") got = { response: revive(got.response), state: revive(got.state) };
  } catch (err) { gerr = err; }
  try { want = oracle.claudeToOpenAIResponse(c, s, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify([c, s]).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 350));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 350));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
