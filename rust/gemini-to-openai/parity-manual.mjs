// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const E = { now: 1700000000000 };
let pass = 0, fail = 0;
const cases = [];
const resp = (c, s, e = E) => cases.push([c, s, e]);
const cand = (parts, extra = {}) => ({ response: { candidates: [{ content: { parts }, ...extra }] } });

for (const c of [null, 0, "", false, 5, "s", true]) resp(c, {});
resp({}, {}); resp({ response: null }, {}); resp({ response: {} }, {});
resp({ response: { candidates: [] } }, {});
resp({ response: { candidates: [null] } }, {});
resp({ response: { candidates: [0] } }, {});
resp({ response: { candidates: [5] } }, {});
resp({ response: { candidates: ["s"] } }, {});
resp({ candidates: [{}] }, {});
resp({ response: { candidates: [{}] } }, {});
resp(cand([{ text: "hi" }]), null);
resp(cand([{ text: "hi" }]), 5);
resp(cand([{ text: "hi" }]), "s");
resp(cand([{ text: "hi" }]), { messageId: "pre" });
resp(cand([{ text: "hi" }]), { messageId: 0 });
resp(cand([{ functionCall: { name: "raw", args: { a: 1 } } }]), { messageId: "m", toolNameMap: new Map([["raw", "mapped"]]) });
resp(cand([{ functionCall: { name: "raw" } }]), { messageId: "m", toolNameMap: {} });
resp(cand([{ functionCall: { name: "raw" } }]), { messageId: "m", toolNameMap: 5 });
resp(cand([{ functionCall: { name: "raw" } }]), { messageId: "m", toolNameMap: null });
resp({ response: { responseId: "rid", modelVersion: "mv", candidates: [{}] } }, {});
resp({ response: { candidates: [{}] } }, { model: "keep" });
resp({ response: { candidates: [{}] } }, { model: 0 });
resp(cand("str"), {});
resp(cand(5), {});
resp(cand({}), {});
resp(cand(null), {});
resp(cand([{ text: "a" }, { text: "b" }]), {});
resp(cand([{ text: "" }, { text: null }, { text: 0 }, { text: false }]), {});
resp(cand([{ text: "x", thought: true }]), {});
resp(cand([{ text: "x", thought: 1 }]), {});
resp(cand([{ text: "x", thought: "true" }]), {});
resp(cand([{ text: "t", thoughtSignature: "sig1" }]), {});
resp(cand([{ text: "t", thought_signature: "sig2" }]), {});
resp(cand([{ thoughtSignature: "sig", functionCall: { name: "f", args: {} } }]), {});
resp(cand([{ thoughtSignature: "sig" }]), {});
resp(cand([{ thoughtSignature: "sig" }, { functionCall: { name: "f" } }]), {});
resp(cand([{ thoughtSignature: 5, text: "t" }]), {});
resp(cand([{ thoughtSignature: "", text: "t" }]), {});
resp(cand([{ thoughtSignature: null, text: "t" }]), {});
resp(cand([{ functionCall: { name: "f", args: { x: [1, "a", null] } } }]), {});
resp(cand([{ functionCall: { name: "f", args: "str-args" } }]), {});
resp(cand([{ functionCall: { name: "f", args: 5 } }]), {});
resp(cand([{ functionCall: { name: "f" } }]), {});
resp(cand([{ functionCall: { name: "f", args: null } }]), {});
resp(cand([{ functionCall: { name: "f", args: false } }]), {});
resp(cand([{ functionCall: { name: "f", id: "custom-id", args: {} } }]), {});
resp(cand([{ functionCall: { name: "", args: {} } }]), {});
resp(cand([{ functionCall: {} }]), {});
resp(cand([{ functionCall: null }]), {});
resp(cand([{ functionCall: 5 }]), {});
resp(cand([{ functionCall: "s" }]), {});
resp(cand([{ functionCall: { name: "a" } }, { functionCall: { name: "b" } }, { functionCall: { name: "c" } }]), {});
resp(cand([{ inlineData: { mimeType: "image/jpeg", data: "aGk=" } }]), {});
resp(cand([{ inline_data: { data: "eA==" } }]), {});
resp(cand([{ inlineData: { mime_type: "image/gif", data: "Zg==" } }]), {});
resp(cand([{ inlineData: { data: "" } }]), {});
resp(cand([{ inlineData: { data: "eA==", mimeType: "" } }]), {});
resp(cand([{ inlineData: 5 }]), {});
resp(cand([{ inlineData: { data: "eA==" }, text: "txt" }]), {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "f" } }] }, finishReason: "STOP" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "MAX_TOKENS" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "SAFETY" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "stop" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, candidatesTokenCount: 5, totalTokenCount: 15, cachedContentTokenCount: 2, thoughtsTokenCount: 3 } } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, totalTokenCount: 20 } } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, totalTokenCount: 5 } } }, {});
resp({ response: { candidates: [{ finishReason: "STOP" }] } }, {});
resp({ candidates: [{ finishReason: "STOP" }], usageMetadata: { promptTokenCount: 1 } }, {});
resp({ response: { candidates: [{ finishReason: "STOP" }], usageMetadata: null } }, { usage: { pre: 1 } });
resp({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }] }, usageMetadata: { promptTokenCount: 1 } }, {});
resp({ response: { candidates: [{ finishReason: "weird" }] } }, {});
resp({ response: { candidates: [{ finishReason: 5 }] } }, {});
resp({ response: { candidates: [{ finishReason: "" }] } }, {});
resp({ response: { candidates: [{ content: { parts: [{ text: "x", thoughtSignature: "s" }, { functionCall: { name: "f", args: { k: "v" } } }] }, finishReason: "STOP" }] } },
     { messageId: "mm", model: "mod", functionIndex: 5, geminiToolCallCount: 2, pendingThoughtSignature: "ps", sessionId: "sess", usage: { old: 1 }, finishReason: "old" });
resp({ response: { candidates: [{}] } }, {}, {});
resp({ response: { candidates: [{}] } }, {}, null);
resp({ response: { candidates: [{}] } }, {}, { now: "x" });
resp({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "f" } }] } }] } }, {}, { now: 0 });
// Array states excluded: named-prop mutations can't cross the JSON wire
// (adapter delegates them; recorded diff covers JSON-visible behavior).

for (const [c, s, e] of cases) {
  let got, want, gerr, werr;
  try { got = rust.geminiToOpenAIResponse(c, s, e); } catch (err) { gerr = err; }
  try { want = oracle.geminiToOpenAIResponse(c, s, e); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify([c, s, e]).slice(0, 150));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 250));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 250));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
