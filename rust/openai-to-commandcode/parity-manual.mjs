// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
// Contract: openaiToCommandCodeRequest(model, body, stream, credentials, entropy)
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { revive } = await import("./revive.mjs");

const E = { now: 1767225600000, uuid: "123e4567-e89b-42d3-a456-426614174000", cwd: "/work/repo", platform: "linux" };
const E2 = { now: 951782400000, uuid: "ffffffff-ffff-4fff-8fff-ffffffffffff", cwd: "C:\\repo", platform: "win32" };

let pass = 0, fail = 0;
const cases = [];
const resp = (...args) => cases.push(args);
const msg = (o) => ({ role: "user", content: "hi", ...o });
const body = (o) => ({ messages: [], ...o });

for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }, { messages: {} }]) resp("m", b, true, null, E);
resp("m", {}, true, null, E); resp(5, { messages: [] }, "s", null, E);
resp("m", body({ messages: "keepme" }), true, null, E);
resp("m", body({ messages: [null, 5, "s", {}, { role: "user", content: "x" }] }), true, null, E);
resp("m", body({ messages: [msg({ role: "system", content: "sys" })] }), true, null, E);
resp("m", body({ messages: [msg({ role: "assistant", content: "" })] }), true, null, E);
resp("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }, { type: "text", text: 5 }, { type: "text", text: true }, { type: "text", text: [1, 2] }, { type: "text", text: {} }, { type: "text" }, null, 5, "s"] })] }), true, null, E);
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
  { type: "image", image: "data:image/png;base64,QQ==" },
  { type: "image", image: "data:image/png;base64,QQ==", mimeType: "image/webp" },
  { type: "image", image: "notdata", source: { type: "base64", data: "aGk=", media_type: "image/jpeg" } },
  { type: "image", source: { type: "base64", data: "eA==" } },
  { type: "image", image: "data:bad", text: "fallback" },
  { type: "image", image: "data:image/png;base64,QQ==", source: { type: "base64", data: "eA==" } },
  { type: "image", image: 5, text: "numimage" },
] })] }), true, null, E);
resp("m", body({ messages: [
  msg({ role: "assistant", content: "calling", reasoning_content: "why", tool_calls: [
    { id: "c1", type: "function", function: { name: "fn", arguments: '{"a":1}' } },
    { id: "c2", function: { name: "g", arguments: "bad{" } },
    { id: "c3", function: { name: "h", arguments: "" } },
    { id: "c4", function: { name: "i", arguments: 5 } },
    { id: "c5", function: { name: "j", arguments: { o: 1 } } },
    { id: "c6", function: { name: "k", arguments: "null" } },
    { id: "c7", function: { name: "l", arguments: "1e999" } },
    { id: "c8", function: { name: "m" } },
    { id: "c9", function: null, name: "n9", input: "raw9" },
    { id: "ca", name: "flat", input: { k: 1 } },
    { id: "cb", function: { name: "fn2" }, input: "tcinput" },
    null, 5, "s",
  ] }),
  msg({ role: "tool", tool_call_id: "c1", content: "result" }),
  msg({ role: "tool", tool_call_id: "c2", content: [{ type: "text", text: "r2" }, "s"] }),
  msg({ role: "tool", tool_call_id: "cX", name: "explicit", content: "r3" }),
  msg({ role: "tool", tool_call_id: "cX", content: "r4" }),
  msg({ role: "tool", content: "noid" }),
  msg({ role: "tool", tool_call_id: "c1", content: "err", is_error: true }),
  msg({ role: "tool", tool_call_id: "c1", content: "err2", status: "error" }),
] }), true, null, E);
resp("m", body({ messages: [
  msg({ role: "assistant", tool_calls: [{ id: "early", function: { name: "late" } }] }),
  msg({ role: "tool", tool_call_id: "early", content: "r" }),
] }), true, null, E);
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: "yes" })] }), true, null, E);
resp("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: 5 })] }), true, null, E);
resp("m", body({ messages: [msg({ role: "assistant", reasoning: "r", thought: "t", reasoning_content: "rc" })] }), true, null, E);
resp("m", body({ messages: [msg({ role: "assistant", reasoning_content: "  " })] }), true, null, E);
resp("m", body({ messages: [], temperature: 0.5, max_tokens: 100, top_p: 0.9, tools: [{ t: 1 }], tool_choice: "auto", reasoning_effort: "high" }), true, null, E);
resp("m", body({ messages: [], temperature: null, max_tokens: undefined, top_p: 0, max_output_tokens: 77 }), true, null, E);
resp("m", body({ messages: [], tools: [
  { type: "function", function: { name: "f1", description: "d", parameters: { type: "object" } } },
  { type: "function", function: { name: "f2" } },
  { name: "plain", input_schema: { s: 1 } },
  { name: "plain2", parameters: { p: 1 } },
  { name: "skip" },
  null, 0,
] }), true, null, E);
resp("m", body({ messages: [], tools: "x" }), true, null, E);
resp("m", body({ messages: [], reasoning_effort: null, output_config: { effort: "low" }, reasoning: { effort: "min" } }), true, null, E);
resp("m", body({ messages: [], reasoning_effort: null, reasoning: "str" }), true, null, E);
resp("m", body({ messages: [], custom: { d: [1] }, z: null }), true, null, E);
// stream variants
for (const s of [false, 0, null, "false", undefined, {}, []]) resp("m", body({ messages: [] }), s, null, E);
// credentials / session uuid
resp("m", body({}), true, { _clientSessionId: "sess-1" }, E);
resp("m", body({}), true, { _clientSessionId: "" }, E);
resp("m", body({}), true, { _clientSessionId: 42 }, E2);
resp("m", body({}), true, null, E);
resp("m", body({}), true, "cred", E);
resp("m", body({}), true, { _clientSessionId: {} }, E); // plain object -> "[object Object]" (custom toString fns cant cross the wire)
// entropy edges
resp("m", body({}), true, null, { now: 0, uuid: "u", cwd: "/x", platform: "linux" });
resp("m", body({}), true, null, { now: -62167219200000, uuid: "u", cwd: "/x", platform: "linux" });
resp("m", body({}), true, null, { now: 253402300800000, uuid: "u", cwd: "/x", platform: "linux" });
resp("m", body({}), true, null, { now: NaN, uuid: "u", cwd: "/x", platform: "linux" });
resp("m", body({}), true, { _clientSessionId: "s" }, { now: 1767225600000, cwd: "/x", platform: "linux" });
resp("m", body({}), true, null, null);           // entropy null -> throws
resp("m", body({}), true, null, {});             // entropy {} -> now undefined -> RangeError
resp("m", body({}), true, null, { now: 1767225600000 }); // missing uuid/cwd/platform

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.openaiToCommandCodeRequest(...args); if (got && typeof got === "object") got = revive(got); } catch (err) { gerr = err; }
  try { want = oracle.openaiToCommandCodeRequest(...args); } catch (err) { werr = err; }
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
