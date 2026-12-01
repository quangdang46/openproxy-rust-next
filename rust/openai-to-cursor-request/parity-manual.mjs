// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let pass = 0, fail = 0;
const cases = [];
const resp = (...args) => cases.push(args);
const msg = (o) => ({ role: "user", content: "hi", ...o });
const body = (o) => ({ messages: [], ...o });

for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }, { messages: { length: 1, 0: msg({}) } }, { messages: "abc" }]) resp("m", b, true, {});
resp("m", {}, true, {}); resp(5, { messages: [] }, "s", null);
resp("m", body({ messages: [null, 5, "s", {}] }), true, {});
resp("m", body({ messages: [msg({ role: "system", content: "sys" })] }), true, {});
resp("m", body({ messages: [msg({ role: "system", content: [{ type: "text", text: "a" }, { type: "text", text: 5 }, { type: "image", text: "x" }, null, "s"] })] }), true, {});
resp("m", body({ messages: [msg({ role: "developer", content: "dev" })] }), true, {});
resp("m", body({ messages: [msg({ role: "assistant", content: "" })] }), true, {});
resp("m", body({ messages: [msg({ role: "assistant", content: [{ type: "text", text: "part" }, { type: "image_url", image_url: {} }] })] }), true, {});
resp("m", body({ messages: [msg({ role: "tool", tool_call_id: "call_1\nextra", name: "mytool", content: [{ type: "text", text: "r" }] })] }), true, {});
resp("m", body({ messages: [msg({ role: "tool", tool_call_id: 5, content: "x" })] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: "calling", tool_calls: [
    { id: "call_1", type: "function", function: { name: "fn", arguments: "{}" } },
    { index: 0, id: "call_2", function: { name: "g" } },
    null, "s", { id: "a\nb", function: { name: "n" } },
  ] }),
  msg({ role: "tool", tool_call_id: "call_1", content: "out" }),
  msg({ role: "tool", tool_call_id: "a", content: "out2" }),
] }), true, {});
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: "yes" })] }), true, {});
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: [null, 5, "s", {}] })] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "text", text: "let me" }, { type: "tool_use", id: "tu1", name: "search", input: { q: "x" } }, { type: "tool_use" }, null, "s" ] }),
  msg({ role: "tool", tool_call_id: "tu1", content: "found" }),
] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "f" }] }),
  msg({ role: "user", content: [
    { type: "text", text: "check this" },
    { type: "tool_result", tool_use_id: "t1", content: "res" },
    { type: "tool_result", tool_use_id: "unknown", content: [{ type: "text", text: "nested" }] },
    { type: "image", text: "skip" }, null, 5, { type: "text", text: 7 },
  ] }),
] }), true, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: "only" }] })] }), true, {});
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "" }, { type: "image" }] })] }), true, {});
resp("m", body({ messages: [msg({ role: "tool", tool_call_id: "id<&>", name: "n<&>", content: "ab\u0001c\u007Fd" })] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "x<y", name: "a&b", input: { s: "<&>" } }] }),
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "x<y", content: "<&>result" }] }),
] }), true, {});
resp("m", body({
  messages: [msg({ role: "user", content: "hi" })],
  user: "strip", metadata: { a: 1 }, tool_choice: "auto", stream_options: {}, system: "sys",
  temperature: 0.7, max_tokens: 100, custom: { nested: [1, 2] },
}), true, { ignored: true });
resp("m", [1, 2, 3], true, {});
resp("m", "abc", true, {});
resp("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "early", content: "r" }),
  msg({ role: "assistant", content: [{ type: "tool_use", id: "early", name: "late-name" }] }),
] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [{ id: "dup", function: { name: "first" } }, { id: "dup", function: { name: "second" } }] }),
  msg({ role: "tool", tool_call_id: "dup", content: "r" }),
] }), true, {});
resp("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "j1", name: "f", input: undefined }, { type: "tool_use", id: "j2", name: "f", input: "str" }, { type: "tool_use", id: "j3", name: "f", input: [1, "a", null] }] }),
] }), true, {});

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.openaiToCursorRequest(...args); } catch (err) { gerr = err; }
  try { want = oracle.openaiToCursorRequest(...args); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify(args).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
