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

for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }, { messages: {} }]) resp("m", b, true);
resp("m", {}, true); resp(5, { messages: [] }, "s");
resp("m", body({ messages: "keepme" }), true);
resp("m", body({ messages: 42 }), false);
resp("m", body({ messages: null }), true);
resp("m", body({ messages: [null, 5, "s", {}] }), true);
resp("m", body({ messages: [msg({ role: "system", content: "sys" })] }), true);
resp("m", body({ messages: [msg({ role: "assistant", content: "" })] }), true);
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }, { type: "text", text: 5 }, { type: "text", text: true }, { type: "text", text: [1, 2] }, { type: "text", text: {} }, { type: "text" }, null, 5] })] }), true);
resp("m", body({ messages: [msg({ role: "user", content: [
  { type: "text", text: "look" },
  { type: "image_url", image_url: { url: "data:image/png;base64,QQ==" } },
  { type: "image_url", image_url: "data:image/jpeg;base64,RA==" },
  { type: "image_url", image_url: { url: "http://x" } },
  { type: "image_url", image_url: { url: "data:;base64,x" } },
  { type: "image_url", image_url: { url: "data:a;base64," } },
  { type: "image_url", image_url: { url: "data:a;base64,x\ny" } },
  { type: "image_url", image_url: { url: "data:a;b;base64,p" } },
  { type: "image_url" }, { type: "image_url", image_url: 5 }, { type: "image_url", image_url: "" },
] })] }), true);
resp("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [{ id: "c1", function: { name: "fn" } }] }),
  msg({ role: "tool", tool_call_id: "c1", content: "result" }),
  msg({ role: "tool", tool_call_id: "c2", name: "fb", content: "r2" }),
  msg({ role: "tool", tool_call_id: "c3", content: "" }),
  msg({ role: "tool", content: "no id" }),
] }), true);
resp("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "early", content: "r" }),
  msg({ role: "assistant", content: "", tool_calls: [{ id: "early", function: { name: "late" } }] }),
] }), true);
resp("m", body({ messages: [
  msg({ role: "assistant", content: "calling", tool_calls: [
    { id: "c1", index: 2, function: { name: "fn", arguments: '{"a":1}' } },
    { id: "c2", function: { name: "g", arguments: "bad{" } },
    { id: "c3", function: { name: "h", arguments: "" } },
    { id: "c4", function: { name: "i", arguments: 5 } },
    { id: "c5", function: { name: "j", arguments: { o: 1 } } },
    { id: "c6", function: { name: "k", arguments: "null" } },
    { id: "c7", function: { name: "l", arguments: "1e999" } },
    { id: "c8", function: { name: "m" } },
    { id: "c9", function: null },
    { id: "ca", function: { arguments: "[1,2]" } },
    null, 5, "s", {},
  ] }),
] }), true);
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: "yes" })] }), true);
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: 5 })] }), true);
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: {} })] }), true);
resp("m", body({ messages: [], temperature: 0.5, max_tokens: 100, top_p: 0.9, tools: [{ t: 1 }], tool_choice: "auto" }), true);
resp("m", body({ messages: [], temperature: null, max_tokens: undefined, top_p: 0 }), true);
resp("m", body({ messages: [], tools: "x", tool_choice: "" }), true);
resp("m", { messages: [], custom: { d: [1] }, z: null }, true);

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.openaiToOllamaRequest(...args); } catch (err) { gerr = err; }
  try { want = oracle.openaiToOllamaRequest(...args); } catch (err) { werr = err; }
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
